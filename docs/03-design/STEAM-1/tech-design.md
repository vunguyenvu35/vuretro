---
id: TD-STEAM-1
status: implemented (slices 1-3 merged on main: 8ceb5d5, 5e3f3fc, 35150c3; slice 4, docs and finish, open; not released)
date: 2026-12-23
author-role: ta
sources: >
  docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md (section 4, D1 D3 D4 D5 D7; revision of 2026-12-22);
  docs/03-design/STEAM-1/screen-spec.md (2.2 lines 69-75: Stop setup, Ready detection; read for the revision of 2026-12-22);
  crates/library/src/adapters/engines.rs download_file (256 KiB chunk loop) and wine_installer.rs download_checked (one read_to_end), read on main for D1;
  docs/01-business-analysis/spec/steam.md (SPEC-STEAM, approved 2026-12-21, D-Q01..D-Q08, D-LOGIN);
  docs/06-governance/decisions/CD-027.md (by reference in the spec);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (E1 results, RULE-WINE-10..21, E2 preparation);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (start modes A/B/C, Q-05 hand-off);
  docs/04-wbs/backlog.md rows PC-HANDOFF-1, PFX-WINVER-1, INST-ENGINE-1, PC-QUICKEXIT-1, STEAM-1;
  docs/02-architecture/ARCHITECTURE.md (sections 2, 4.1, 5.2, 7, 12 Data directory); docs/02-architecture/INTERFACE-SPEC.md (2.4, 2.5, 6.2, 8);
  ADR-004 (staging, .del rename, FreeSpace), ADR-005 (marks, capped logs), ADR-006 (fetched tool, pin), ADR-007 (game-exited payload);
  code read on main at e27da39: crates/core/src/service.rs (Running 99, App fields 270-300, launch_game 1606, launch_pc 2022, begin 2311, watch 2418, quick_exit 2461, stop_game 2487, finish 2497, remove_one 1405, overview 691);
  crates/core/src/ports.rs (NativeSpec, Exit, GameProcess, Launcher, NativeInstaller); crates/core/src/model.rs (GameEntry 115, GameView 462, game_views 518);
  crates/core/src/paths.rs (cover_file 169, native_log 127); crates/core/src/quickexit.rs (Cause); crates/core/src/storage.rs;
  crates/library/src/adapters/engines.rs (SIKARUGIR, engine_for 140, locate_or_fetch 159, env_for 399);
  crates/library/src/adapters/wine_installer.rs (machine_env 542, spec 575, download_checked 716, wineserver_command 1468, stop_wine 1479, make_prefix 1532, apply_windows_version 2074, resolve_wine 2986, sandbox_prefix 3641);
  crates/library/src/adapters/launcher.rs (Runner, cleanup, spawn_native); crates/library/src/adapters/storage.rs (report 73, copies_in_use);
  crates/library/Cargo.toml (sysinfo features system, disk); crates/core/data/systems.json (windows: folder_only, pcgame);
  src-tauri/src/commands/launch.rs (watch, launch_game, Exited); src-tauri/src/main.rs (plugins, .run without RunEvent handler); src-tauri/src/front.rs (raise_wine_game); ui/src/lib/api.js 81.
  Nothing was run for this design; no web page was read.
  Status block "As built (2026-12-23)" added by DOCREF-SAD-1: git log of main and the files of crates/library/src/adapters/steam/, crates/core/src/ (steam*.rs, service/), src-tauri/src/commands/steam*.rs, src-tauri/src/main.rs read on main at 82836a3; the design text below is unchanged apart from the superseded markers.
links: STEAM-1 (docs/04-wbs/backlog.md); ADR-008 (shared Steam setup and supervisor), ADR-009 (Valve's installer), ADR-010 (Steam games in the library and Play), all Accepted 2026-12-21; docs/03-design/STEAM-1/screen-spec.md (Designer, being written in parallel, not read by the TA); docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md (Domain expert answers to Q-19..Q-27 and the G-1 plan, read after the first draft and folded in)
---
Role: ta

# Tech design: Steam (the Windows client under Wine) in vuretro on macOS (STEAM-1)

Level 2. Status: **implemented, slices 1-3 merged** (see "As built" below); approved for build 2026-12-21 when ADR-008, ADR-009 and ADR-010 were Accepted. The text below is the design as approved and revised; where it differs from the code, the "As built" block and the revisions win. When it was approved, nothing here was built or run. The Engineer starts each slice only when the G-1 items it depends on (section 12, column "Depends on"; section 14) have passed (D-Q08); points marked **[G-1]** or **[DE Q-nn]** stay open until then and may change the adapter, not the contracts below, unless section 14 says otherwise.

### As built (2026-12-23, DOCREF-SAD-1)

| Slice | Merged on `main` | Notes |
|---|---|---|
| 1 Setup + Open Steam | 8ceb5d5 (2026-12-22) | its environment probe showed a running Steam as `stopped` on Sikarugir (accepted gap, STEAM-STATE-1) until slice 3 |
| 2 Steam games in the library | 5e3f3fc (2026-12-23) | |
| 3 Play | 35150c3 (2026-12-23) | ADR-011 tie in force for the supervisor and Play; DEF-STEAM3-07 (bb3174a): the steady follow checks the game's known PIDs with a full look every 10 s, `steam.log` rotates to `steam.log.1` at a Steam start |
| 4 Docs and finish | open | SAD and ADR status lines brought up to date by DOCREF-SAD-1; INTERFACE-SPEC, DATA-DICTIONARY and SECURITY-PRIVACY are DOCREF-IFDD-1; user guide and PC-INSTALL are other items |

File names as built (they differ from section 1, the responsibilities do not):

| Design (section 1) | As built |
|---|---|
| `adapters/steam/manifest.rs` (KeyValues reader) | `vdf.rs` (the reader) and `library.rs` (libraryfolders, manifests, `steam_hidden.json`) |
| `adapters/steam/game.rs` (`SteamGameProcess`) | `play.rs` |
| `src-tauri/src/steam_watch.rs` (supervisor thread) | `watch` in `src-tauri/src/commands/steam.rs` (plus `steam_library.rs`, `steam_play.rs` for the slice 2 and 3 commands) |
| probe in `probe.rs` only | `probe.rs` plus `matching.rs` (tie and classification, ADR-011), `tie_macos.rs` (descriptors and mapped regions), `registry.rs` (`ActiveUser`), `guard.rs` (credential guard, D5), `log.rs`, `real.rs` (`SteamSys` on the real machine) |
| core `src/steam.rs` and `service.rs` | `steam.rs`, `steam_library.rs`, `steam_play.rs` (pure) and the use cases in `service/steam.rs`, `service/steam_library.rs`, `service/steam_play.rs` |

Superseded text: the `WINEPREFIX` environment probe in section 0 ("Supervisor"), in 4.2 step 1 and in the G-1 column of 14 ("Probe facts") is replaced by ADR-011 (the Wine server-directory tie; no process environment is read) and by the revisions of 2026-12-22 (G-1 B2) and 2026-12-23; the text is kept as the record of the design.

### Decisions (2026-12-21)

The stakeholder (vuvn), in his own words "theo khuyến nghị, duyệt hết ADR" (relayed by the PM), accepted all three ADRs as recommended:

| ADR | Accepted | What it fixes in this design |
|---|---|---|
| ADR-008 | option A, probe P1, the lifecycle of 4.4-4.5 | one setup at `<data>/native/steam/{state.json v1, prefix/}` on Sikarugir only, Windows 10 last (sections 2, 3); a probe-based supervisor with no credential read (4.2); start when needed, close on quit through a `RunEvent::ExitRequested` hook, bounded 35 s (4.5) |
| ADR-009 | option A, a pinned SHA-256 list (in the spirit of C: an in-app Authenticode check only if Valve changes the installer often) | step 5 of 3.1; new host `cdn.cloudflare.steamstatic.com`; 8 MiB cap |
| ADR-010 | K1 + F1 + I1 | `steam:<appid>` keys with no migration (5.2); following the game by its install folder, Stop ends only its PIDs (6.3); `play_steam_game` plus 7 Steam commands and 3 events, `launch_game` and `game-exited` unchanged (7) |

Still depending on G-1 (not changed by the acceptance): the probe facts (`WINEPREFIX` and the Windows program in process data; `ActiveUser` on sign-in), `-silent` and the Ready time, `-applaunch`, the manifest format on real files, the overlay, and the time limits of 6.5. The SAD, INTERFACE-SPEC (2.8, 4.1, 5, 6.2, 8), DATA-DICTIONARY (1, 3, 10, 12.6) and SECURITY-PRIVACY (1, 2, 5-8) now carry the contracts, marked "accepted, not built".

### Revision 2026-12-22 (the Tester's test plan, section 4)

The contracts accepted in ADR-008/009/010 do not change (no IPC field, no stored-format field, no new command or event). These are rulings on the behaviour inside them:

| Point | Ruling | Sections changed | Slice |
|---|---|---|---|
| D1 Stop setup during a download | both setup downloads become cancellable mid-stream (flag checked per chunk); bounds on how fast Stop takes effect | 3.1 (Cancel), 7.1 (`cancel_steam_setup`), 9, 10 | 1 |
| D3 a folder without `state.json` | `state.json` is written first, before anything else exists in `native/steam/`; Remove also accepts a folder that holds only the app's own `state.json.tmp` or nothing | 2.2, 2.3 step 3, 10 | 1 |
| D4 quick-exit accuracy | `ran_for` = first probe that saw no game process − first probe that saw one (not "last seen"); error within ±`FOLLOW_PROBE`; the 13-17 s band is accepted | 6.3, 6.5, 10 | 3 |
| D5 credential guard | exact rule: names anywhere, folders only relative to the Steam install root, case-folded compare, `..` refused | 4.2 (new "The guard"), 10 | 1 (guard), 2 (manifest reads go through it) |
| Open question: dialog to "ready" by itself | yes, through `steam-state`; the signed-in check that makes it possible arrives with slice 3 | 4.4, 7.1 (`setup_steam`), 12 | 1 (UI listens), 3 (check) |
| D7 installer pin may be stale | note only; checked during G-1 by the Domain expert | 11, 14 | none |
| Slice 3 conformance (TA-REVIEW-STEAM-1-S3, r2 re-check) | process match by positive evidence only (`WINEPREFIX`, or a Unix-form program under `<prefix>/`); the wineserver fallback is withdrawn; Steam and its UI told by name before the game folder; the game folder must resolve inside the prefix (any drive letter that leads inside it) and end in `steamapps/common/<name>`; `EARLY_END` exact rule; port `launch` takes the checked game; `launch_game` refuses `steam:` paths | 4.2, 4.3, 6.3, 6.5, 7.3 | 3 |
| D5b hard link (Tester, slice 2 round, 2026-12-22) | a hard link named like a manifest cannot be told apart by path; accepted as a residual risk, because only the parsed fields of a top-level `AppState` / `libraryfolders` block ever leave memory and Steam's login files have neither; cheap hardening (refuse `nlink > 1`) recommended, not required | 4.2 ("Hard links"), 10 | 2 (should-fix, may land at the slice 1/2 reconciliation) |

### Revision 2026-12-22 (G-1 B2): how a process is tied to the Steam prefix (ADR-011, **Accepted 2026-12-22, in force**)

(Correction, DE tie check 2026-12-22: `WINEPREFIX` is in the kernel's process data; only `ps -E` hides it; not brought back, see ADR-011 "Conditions for revisiting".) G-1 (DE report `2026-12-22-g1-results.md`, section 3) showed that on Sikarugir 10.0 no Wine process shows its environment. Only `wineserver` shows `WINEPREFIX`. Command lines are Windows form only, and every Wine process has parent PID 1. So neither rule of 4.2 (the `WINEPREFIX` environment, or a Unix program path) can be read, and slice 3 stopped (section 11, row 3). It also means slice 1's supervisor never sees `steam.exe`, so a running Steam shows as `stopped`. ADR-011 (T1) was accepted on 2026-12-22 ("theo khuyến nghị, chọn T1 và merge phần 1 trước"). This section replaces 4.2 step 1 for both slices. Merge order from the same decision: slice 1 merges first with its environment probe and the known gap (a running Steam shows `stopped` on Sikarugir; quit still closes it), and this rule replaces slice 1's probe at the slice 3 merge, with no release in between:

1. **Which processes:** this user's processes whose first argument starts with a Windows-form path (`X:\`, optionally after a `"`), so only Wine programs. `wineserver` and every Mac program are never candidates. Environments are **not** read any more (`sysinfo` without `with_environ`).
2. **Tied to our prefix:** `stat(<prefix>)` once per probe gives `server-<st_dev hex>-<st_ino hex>` (lower case, no leading zeros, Wine's `%llx`). The uid folder is `.wine-<getuid()>`. A candidate is ours when one of its descriptors has a path containing the two components `.wine-<uid>` / `server-<dev>-<ino>`, one after the other. The path is a file's: first the open vnode descriptors; **if none ties it, a bounded pass over the process's file-backed memory regions** (`PROC_PIDREGIONPATHINFO`, or the vnode-only flavour if the SDK has it). The bound is 4096 calls or 10 ms per process, it stops at the first hit, and past the bound the process counts as not ours (ruled after the DE's real tie check: one webhelper only maps its server files). Unix sockets are not read, because on Sikarugir they carry no path and the server directory shows as `tmpmap-*` files (r4, accepted by the TA; if a real Wine process holds them only as mappings, mapped regions are listed too, `PROC_PIDREGIONPATHINFO`). Matching is on the components, not on `/tmp` vs `/private/tmp`. Descriptors come from `libc::proc_pidinfo(pid, PROC_PIDLISTFDS)` and `libc::proc_pidfdinfo` with `PROC_PIDFDVNODEPATHINFO` for each vnode descriptor of the list. If any call fails, the process is not ours (fail closed). The verdict is cached per (PID, process start time, server name) and dropped when the PID is gone, so a steady probe scans only new PIDs. "Ours" is cached at once; "not ours" only once the process is at least 5 s old, so a Wine process that has not reached its server yet is asked again (r4, accepted).
3. **What it is:** the **program path only**, never the rest of the command line. That is the first argument up to and including the first `.exe` (case-insensitive) that is followed by the end, a space or a `"`. This works whether `sysinfo` gives the arguments split or the whole Windows command line as one string; it was not recorded at G-1, so both shapes are tested. Compare without regard to case. `steam.exe` and `steamwebhelper.exe` are told by name first. Then the game, when the program is under one of the Windows forms of the install folder (drive letters of the prefix, as r2). Everything else, including `SteamService.exe /installscript ...\common\<game>\...` and `gameoverlayui64.exe`, is other.
4. **Unchanged:** the install-folder rule of 6.3; Stop by PID (SIGTERM, then SIGKILL after 3 s, PIDs re-tied and re-classified before SIGKILL); `ran_for` (D4); the time limits of 6.5. G-1 B4 measured a hand-off of about 1 s and the game up at +57 s on its first launch, inside `GAME_START_LIMIT` = 180 s. `ActiveUser` (4.2 step 2) is confirmed: non-zero 51 s after a warm start, and 0 after a clean exit.
5. **Budget (9):** a probe with no new PIDs costs one `sysinfo` refresh (command lines and users), one `stat` and the cache lookups. A new Wine PID costs 1 + N descriptor calls (N = its descriptors). Target unchanged: ≤ 20 ms per probe; measured by an ignored timing test and a `steam.log` line with the probe duration at R-3.
6. **Not used:** `cwd` (ADR-011 T2) and `RunningAppID` (T3). `user.reg` is never opened: it holds `AutoLoginUser`, the account name (RULE-WINE-44).

### Revision 2026-12-23 (first real Play: "Steam did not start" while Steam ran) - in force, inside ADR-011

Source: DE report `2026-12-23-steam-handoff-app-prefix.md`, section 7 (inference, not reproduced). In the app prefix, Wine processes hold the server directory **only as mappings** (about 2,950 regions in a small process). The bounded region walk ran out of budget. A bounded walk at age ≥ 5 s was then cached as "not ours" for the life of the process, so `steam.exe` stayed hidden, and `EARLY_END` failed Play after 10 s. Rulings:

1. **Never cache "not ours" from an incomplete walk.** A walk that stops on the call or time bound keeps a **resume cursor** per (PID, start time): the next probe continues from the last address, it does not restart. Only these results are cached: "ours" (a hit), or "not ours" after a **complete** walk (end of the address space) or a failed call, in both cases only on a process at least 5 s old (the ADR-011 r4 settle rule; a younger process is walked again from 0; clarified 2026-12-23 at r9). Drop the per-walk 4096-call bound. Keep a lifetime cap of 65,536 calls per process, plus the rule that the address must increase.
2. **Walk only what matters, in order, within one budget per probe.** Classify by program path first; that needs no tie. Then walk, in this order:
   - processes classified `Steam`;
   - the `Game` of the current launch (when one is being followed);
   - `Helper`;
   - `Other`, only when nothing of the first three is tied, and only for `probe.any`.

   Total region-walk time per probe: at most **6 ms** across all processes. A process may use the whole remaining budget. Whatever is left over continues at the next probe through its cursor. A warm probe with nothing left to walk does no walk at all. So the probe stays under 20 ms: the `sysinfo` refresh measured 9.3 ms in release, plus at most 6 ms of walk. A full walk of a large `steam.exe` may take several probes, and step 3 covers that gap.
3. **The `steam.exe` the app spawned is ours by construction.** This is an added positive signal, consistent with ADR-011, not a weaker rule: the app itself created it, with the Steam prefix's `WINEPREFIX`, through the one command builder.
   - **Which spawns count.** When the app starts Steam (`Steam(Silent)` for Play, `Steam(Plain)` for Open Steam or setup's first start), record the child's (PID, start time) and keep its `Child` handle. `try_wait` it at every probe, to reap it and to know when it exits.
   - **What it counts as.** While that same PID and start time are alive, it counts as `Steam` for `steam_running`, whatever its command line shows. G-1: the spawned PID **is** `steam.exe`; before Wine rewrites the arguments the command line may still be the loader's.
   - **Which spawns never count.** Hand-off processes (`AppLaunch`, `Uninstall`, `Shutdown`) and the `reg query` are never recorded as Steam.
   - **Where it lives.** In memory only. After a vuretro restart, the region walk alone adopts a running Steam, as before.
4. **`EARLY_END` (replaces the 4.3 rule for a Steam the app started).** Play fails with `steamDidNotStart` only when one of these holds:
   - (a) the spawned child **exited** within `EARLY_END` (10 s) of the spawn, and nothing of the prefix is seen 10 s later (no tied process and no prefix `wineserver`); this allows a self-update re-exec;
   - (b) there is no child (Steam was already running, or was started elsewhere) and nothing of the prefix has been seen for 10 s in a row.

   While the child is alive, or anything of the prefix is seen, Play waits; `READY_LIMIT` = 210 s stays the overall bound, giving `notReady`. The spawn itself failing stays `steamDidNotStart` at once.
5. **Diagnostics on every Play failure** (any kind except `cancelled`): one `steam.log` line, numbers only, with these fields:
   - "Play failure tie: N processes; walks: H tied, P partial (cursor), F not tied; spawned child alive: yes/no, exit code: <n or none>".

   Same line at the end of a game, as now.
6. **One environment for every Steam command** (RULE-WINE-50: a launcher without the server's `WINEMSYNC`/`ROSETTA_ADVERTISE_AVX`/overrides crashed with SIGFPE, exit 136).
   - Add a test that builds every `Action` (`Silent`, `Plain`, `AppLaunch`, `Uninstall`, `Shutdown`, `ServerKill`, `ServerWait`, `RegQueryActiveUser`, `SetWindows10`, `Install`) and asserts the same environment for all of them. The only differences allowed are arguments and, where documented, the working folder.
   - Uninstall uses the handler's form `steam.exe -- steam://uninstall/<appid>` (G-1 proved `--` for `steam://install`). The "no `-login`" test covers it.
7. **Tests (red first).**
   - A bounded walk at age ≥ 5 s is not cached and resumes from its cursor.
   - A complete walk with no hit is cached as not ours.
   - The per-probe budget is shared, and `Steam` is walked before `Other`.
   - The spawned child counts as `Steam` while alive, whatever its command line, and not after it exits or after a start-time change.
   - A hand-off child is never `Steam`.
   - `EARLY_END`: child alive for 60 s with no tie → no `steamDidNotStart`; it ends with `notReady` at 210 s, or proceeds once signed in. Child exits at 3 s with nothing seen → `steamDidNotStart` at about 13 s. Child exits with a prefix wineserver still seen → it keeps waiting.
   - The diagnostics line is written on every failure kind except `cancelled`.
   - The environment-equality test and the `--` uninstall form.

Evidence labels: **read** (code or document read for this design), **DE** (the Domain expert's reports; their own label kept: confirmed (machine), hypothesis, doc/knowledge), **doc/knowledge** (my own prior knowledge of public documentation, not re-read today), **opinion** (my judgement, no evidence). Points that rest on the Domain expert's answers of 2026-12-21 (Q-19..Q-27, report `2026-12-21-steam-answers-g1-plan.md`, mostly documentation until G-1) or wait for G-1 are marked **[DE Q-nn]** or **[G-1]**; section 14 lists them in one place. Rule IDs follow the Domain expert's renumbering proposal (Q-26): the black window on Staging is RULE-WINE-24 (the spec's diagnosis RULE-WINE-09); RULE-WINE-12..21 keep their spike numbers.

## 0. Summary

- **Where Steam lives (Q-09, ADR-008):** one shared Steam setup per Mac user at `<data>/native/steam/`, with its own Wine prefix `prefix/`, a versioned `state.json` and nothing else. Every game Steam installs lands in `prefix/drive_c/Program Files (x86)/Steam/steamapps/`. It is not under `native/pc/`, so no Windows-game rule (one prefix per game, leftover sweep, storage "leftover" detection) touches it. Remove Steam deletes that one folder: the client, the login tokens Steam saved, every Steam game, and the saves games kept inside the prefix.
- **Engine (Q-12):** Steam always runs on the pinned Sikarugir 10.0 engine through one function, never through `engine_for` or a profile. INST-ENGINE-1 does not block.
- **Supervisor (Q-14, Q-05, ADR-008):** *(the `WINEPREFIX` environment probe in this bullet is superseded by ADR-011; see "As built")* a `SteamHost` port in `vuretro-core`, implemented in `vuretro-library::adapters::steam`. State comes from a **probe**, not from a child handle: the processes whose environment carries `WINEPREFIX=<steam prefix>`, plus, only while a launch waits, the registry value `HKCU\Software\Valve\Steam\ActiveProcess\ActiveUser` read through `wine reg query` (non-zero = signed in). No credential file is ever opened. Steam starts when needed, stays while vuretro is open, and is shut down (`steam.exe -shutdown`, then `wineserver -k` for the Steam prefix only) when vuretro quits.
- **Installer (Q-11, Q-17, ADR-009):** Valve's `SteamSetup.exe` from `cdn.cloudflare.steamstatic.com`, size-capped, checked against a **list of pinned SHA-256 values** in the code before it runs; a mismatch is refused with a plain message. Recommended over an in-app Authenticode check (much more code and new crates) for the MVP.
- **Library (Q-13, ADR-010):** Steam games are read from `libraryfolders.vdf` and `appmanifest_<appid>.acf` on every `overview()` (cheap) and when the supervisor sees the manifests change. Each game is keyed `steam:<appid>` in `library.json`, the same way native games use `native:<id>`. No migration.
- **Play (Q-10, ADR-010):** a new command `play_steam_game(key)` takes the one playing slot, waits for Ready (starts Steam with `-silent` if needed), sends `steam.exe -applaunch <appid>`, then follows **the game's own processes** (those whose program is under the game's install folder). Stop ends only those processes. Steam is never killed at the end of a game, so the PC-HANDOFF-1 defect does not apply to this path and does not block it.
- **Per-game renderer (Q-16):** not in the MVP. Steam games run with the engine's default; games inherit Steam's environment, so only registry-level choices (Wine `AppDefaults`) are possible later (S2).
- **First mergeable step:** slice 1, "Set up Steam + Open Steam + Remove Steam + space + close on quit" (section 12).

## 1. Components and where they live

| Component | Crate / file (new or changed) | Responsibility |
|---|---|---|
| Steam rules and types | `vuretro-core`, new `src/steam.rs` (pure, no I/O) | the key `steam:<appid>` (format, parse); `SteamGame`, `SteamState`, `SteamStatus`, `SteamIssue`, `SetupStep`; the setup plan (ordered steps, resume from marks); the follow rules (from probe snapshots to "starting / running / ended"); the time limits; the free-space verdict for setup |
| Port | `vuretro-core`, `src/ports.rs`: new trait `SteamHost` (every method with a default body that says "this build has no Steam"); `GameProcess` gets one additive default method `ran_for()` | what the use cases need from Steam (section 7.3) |
| Use cases | `vuretro-core`, `src/service.rs`: `App` gets `steam: Option<Box<dyn SteamHost>>` (`with_steam`), and methods `steam_status`, `setup_steam`, `open_steam`, `remove_steam`, `steam_space`, `steam_uninstall_game`, `play_steam_game`, `steam_shutdown`, `steam_tick`; `overview()` merges Steam games; `begin`/`finish`/`quick_exit` use `ran_for()` when a process gives it | the lock, play time, quick exit and library rules stay in one place |
| Steam adapter | `vuretro-library`, new `src/adapters/steam/` (all macOS-only behind `cfg(target_os = "macos")`, except `manifest.rs`): `mod.rs` (`SteamAdapter: SteamHost`), `command.rs` (the one command builder), `setup.rs`, `probe.rs`, `client.rs` (start, open, shutdown, Ready wait), `game.rs` (`SteamGameProcess: GameProcess`), `manifest.rs` (KeyValues/VDF reader, pure, all platforms), `remove.rs` | everything that touches the disk, Wine, Steam or the network for Steam |
| Reused | `engines::locate_or_fetch(SIKARUGIR)`, `engines::env_for`, `wine_installer::machine_env`, `sandbox_prefix`, `download_checked`, the template copy of `make_prefix`, `wineserver_command`/`stop_wine`, the `FreeSpace` seam (ADR-004), `storage::report` | made `pub(crate)` where they are private today; no behaviour change for other games |
| Storage | `vuretro-library::adapters::storage`: one new item, group `steam`, label "Steam (with its games)", not cleanable (removal is `remove_steam`) | REQ-STEAM-23 |
| Shell | `src-tauri`: new `src/commands/steam.rs` (thin commands, section 7.1), a supervisor thread `src/steam_watch.rs` (calls `App::steam_tick` and emits events), `main.rs` (register the commands; switch from `.run(ctx)` to `.build(ctx)` + `.run(|app, event| ...)` for the quit hook; `with_steam(SteamAdapter::new(paths))` on macOS only) | IPC and lifecycle |
| Page | `ui/src/lib/api.js` (new calls; `launchGame` routes a `steam:` key to `play_steam_game`), `ui/src/lib/mock.js` (mock answers and hash routes), the Designer's components | no rules beyond view logic |
| Data | `crates/library/data/steam_hidden.json` (app IDs that are not games) **[DE Q-21]** | REQ-STEAM-12 filter |

Dependency direction is unchanged: `src-tauri` → `vuretro-library` → `vuretro-core`. No new crate is added (the VDF reader is about 150 lines of our own; `sysinfo` with its existing `system` feature lists processes). `crates/core/tests/architecture.rs` keeps `core_is_pure` green because `steam.rs` does no I/O.

## 2. Q-09: where Steam lives, and what Remove Steam deletes

### 2.1 Layout

```
<data>/native/steam/                 the Steam setup (ADR-008); a direct child of native/, never a link
├─ state.json                        {"version":1,...} (2.2); its presence marks the folder as ours
└─ prefix/                           WINEPREFIX of Steam
   ├─ dosdevices/                    c: only (z: removed by sandbox_prefix)
   └─ drive_c/
      ├─ Program Files (x86)/Steam/  the client, its config (login tokens), logs, appcache
      │  └─ steamapps/               appmanifest_<appid>.acf, libraryfolders.vdf, common/<installdir>/
      └─ users/<user>/               Documents, AppData... real folders (sandbox_prefix), game saves
<data>/logs/steam.log                the app's lines plus Wine's output of the Steam process (capped)
<data>/logs/steam-setup.log          the setup's lines, wineboot and installer output (capped, 256 KiB like winetricks.out, ADR-005)
```

Why not under `native/pc/`: `storage::report` treats any folder there that no library entry uses as a removable leftover (read, `report` lines 78-89), and every rule there assumes one game per folder. Why not one prefix per game: RULE-WINE-14 (a game must run under the same wineserver as Steam, DE hypothesis) and D-Q01.

Steam can only see drive `C:` of this prefix (no `z:`), so it cannot put a library folder outside `<data>/native/steam/`. That is what makes "Remove Steam removes every Steam game" true (REQ-STEAM-25). A person who adds a drive in Steam's settings has no drive to pick (opinion: that is acceptable; a second library folder outside the prefix is a later item).

### 2.2 `state.json` (new stored file, version 1, ADR-008)

```json
{
  "version": 1,
  "engine": "sikarugir-10.0",
  "done": ["engine", "prefix", "windows10", "installer", "client"],
  "installer_sha256": "7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb",
  "created": 1797800000
}
```

- `done` holds the setup steps already completed (section 3). A missing or unreadable file means "not set up". A `version` other than 1 is left alone (never deleted automatically) and reported as `incomplete`, so a newer app's folder is not destroyed by an older one.
- No credential, account name or Steam ID is ever written here or anywhere else by vuretro.
- Written with write-to-`.tmp` + rename (the app's usual atomic write).
- **When it is first written (revision 2026-12-22, D3):** as soon as step `space` has passed and before step `engine` starts, with `"done": []` and `created` = now. This is the setup's first write to disk: nothing is ever made in `native/steam/` before `state.json` exists, because the folder itself is made by that write. (`space` writes nothing, so a setup refused for space leaves no folder.) After that, every step that ends adds its mark. A setup that fails or is stopped at any later point therefore always leaves a folder with `state.json`, and Remove Steam (2.3) accepts it.
- **A `native/steam/` without `state.json`** can then come only from a crash between the folder being made and the first rename, or from something that is not vuretro's. Status reports `notSetUp`. Setup: if the folder holds nothing, or only `state.json.tmp`, it writes `state.json` and goes on; if it holds anything else it refuses with `other` (the log says "a Steam folder that this app did not make is in the way: left as it is") and touches nothing.

### 2.3 Remove Steam

1. Refused (`busy`) while setup runs, while a Steam game is starting or running, or while another Steam action holds the `steam` claim.
2. Shut Steam down (section 4.5), then `wineserver -k` for the Steam prefix, then `wineserver -w` bounded to 10 s.
3. Check the path: it is exactly `paths.native_dir().join("steam")`; `symlink_metadata` says a real directory (not a link); and either it holds `state.json` (a real file, not a link), or its only entries are the app's own `state.json.tmp` or none at all (the crash case of 2.2; revision 2026-12-22, D3). Any failure: refuse, delete nothing. A folder with other content and no `state.json` is never deleted (it is not known to be ours).
4. Rename it to `<data>/native/.steam-del-<unix time>` (atomic; Steam is gone from the user's view at once), then delete that folder on a thread (`std::fs::remove_dir_all`, which does not follow links). A leftover `.steam-del-*` from a crash is deleted at the next `remove_steam` or setup (and may be added to the WIZ-ARCHIVE start-up sweep later).
5. `library.json` is not touched: play time of Steam games stays (REQ-STEAM-25). The Steam entries disappear because no manifest is left.

What is deleted, for the Designer's confirmation (constraint to pass through the PM): the client, Steam's saved login, **every game installed through Steam**, and **the saves of games that keep them in Documents or AppData** (they live inside the prefix because `sandbox_prefix` makes those folders real), except what Steam Cloud keeps. The freed space is `steam_space()`.

## 3. Setup (REQ-STEAM-04..07)

### 3.1 The plan (pure, in `core::steam`)

| # | Step (`SetupStep`) | What the adapter does | Mark in `done` |
|---|---|---|---|
| 0 | `space` | free space of the data volume vs `SETUP_NEEDS` = 4 GB, plus 1 GB when the Sikarugir engine is not on the Mac yet (DE Q-24: 2.2 GB measured, about 1.8 times that for the next client update; engine 0.96 GB unpacked, RULE-WINE-33); unreadable = go on | none |
| 1 | `engine` | `engines::locate_or_fetch(paths, Some(SIKARUGIR))` (existing pinned download, 166 MB + 53 MB) | `engine` |
| 2 | `prefix` | the Sikarugir template copied into `prefix/` (the `make_prefix` way; `wineboot --init` into the template the first time), then `sandbox_prefix` | `prefix` |
| 3 | (none in the MVP; DE Q-22 asks for none) winetricks verbs, only if G-1 shows a need | `run_winetricks` with the Steam env | `winetricks:<verb>` |
| 4 | `windows10` | `wine winecfg /v win10` (exactly as E1), `wineserver -w` (10 s), then check `system.reg` holds `"ProductName"="Microsoft Windows 10"`; else `installFailed` | `windows10` |
| 5 | `download` | `download_checked(paths, STEAM_INSTALLER_URL, 8 MiB, sha)` for each pinned value (ADR-009); the bytes go to `prefix/drive_c/steamsetup/SteamSetup.exe` (no `z:` drive) | none (`installer_sha256` recorded) |
| 6 | `install` | `wine C:\steamsetup\SteamSetup.exe /S`, bounded 120 s; then `steam.exe` must exist; the copy of the installer is deleted | `installer` |
| 7 | `firstStart` | start Steam with no flag (E1); wait until the probe sees `steamwebhelper.exe` (the login UI is CEF) and Steam has not ended, bounded `FIRST_START_LIMIT` = 300 s (E1: about 70 s with the first update). Steam's `console_log.txt` line `login window painted` is not used: it is written even when the window is black (RULE-WINE-28, DE confirmed), and Steam's logs stay unread (4.2) | `client` |
| 8 | `signIn` | not a step that runs: setup resolves here and the page says to sign in in Steam's window | none |

Rules the tests pin (spec section 10, item 1): the plan always selects `SIKARUGIR`, whatever `Settings` or any profile says; `windows10` comes after every winetricks step (and after `prefix`); `install` never runs when `download` failed verification; a plan built from a `done` list skips done steps but always re-runs `windows10` if any winetricks step is not done yet. Retry (REQ-STEAM-07): a failed step leaves the earlier marks; the next "Set up Steam" resumes. If `prefix/system.reg` is missing while `prefix` is marked, the marks after `engine` are dropped and the prefix is made again.

One setup at a time: a `Busy` claim `steam` in `App` (the existing pattern). A second call returns `busy` (REQ-STEAM-06). Whether the page shows Cancel is the Designer's (it does: "Stop setup", screen spec 2.2).

**Cancel (`cancel_steam_setup`; revision 2026-12-22, D1).** The screen spec's "Stop setup stops at once" is met; the Designer need not restate it. One flag, set by the command, is checked at every point where setup can wait:

| Where setup is | How the flag is honoured | Stop → `setup_steam` rejects `cancelled` |
|---|---|---|
| between steps | checked before each step | at once |
| `engine` download (166 MB + 53 MB) | checked after every chunk read (the 256 KiB loop of `engines::download_file`); on cancel the partial file and the `.sikarugir-work` folder are deleted, as on a failed download today | ≤ 1 s while data arrives |
| `engine` unpacking | the archive tool (`tar`, the app's own child) is polled every 100 ms and killed on cancel (as built in slice 1 r2, accepted 2026-12-22: same bound as checking between entries; on that stoppable path the tool's output is not copied to `steam-setup.log`); the work folder is deleted (the final engine folder is only made when whole, so nothing half-made is left) | ≤ 1 s |
| `download` (installer, 2.4 MB) | read in chunks with the same check (instead of one `read_to_end`); nothing is written to `drive_c/steamsetup` until the hash is checked, so nothing is left | ≤ 1 s while data arrives |
| a Wine step (`windows10`, `install`) | `wineserver -k` for the Steam prefix only, then the child is waited for (killed by its handle after 2 s) | ≤ 2 s (≤ 4 s if `wineserver -k` itself hangs to its 2 s bound) |
| `prefix` (template copy, and the engine's first template build with `wineboot --init` in the shared `make_prefix`) | not cut midway (accepted 2026-12-22, slice 1 r2): the flag is checked when the step returns, which then rejects `cancelled`; the template build runs in the engine's template prefix, not the Steam prefix, and is the existing path every Windows game uses | when the step ends: a copy takes seconds; the first template build about 30 s, once per engine |
| `firstStart` wait | checked at every probe; Steam itself is left as it is (it ends at quit, 4.5) | ≤ one probe interval (2 s) |

How: the shared download functions gain an optional cancel flag (`Option<&AtomicBool>`, or a cancellable variant beside the existing one); every existing caller passes none and keeps today's behaviour exactly. A cancelled download is reported as `cancelled`, never as `engineDownload` or `installerDownload`. The one case the flag cannot cut is a connection that has stalled inside a single read: then the step ends at the HTTP agent's receive timeout. The page is not held by this: the dialog closes and toast T9 shows at once (screen spec), the `steam` claim lifts when the step has really ended, and a "Set up Steam" pressed in that interval answers `busy` (toast T4). What was done stays marked; the next setup resumes (REQ-STEAM-07).

Quitting vuretro during setup: the quit hook (4.5) ends the Steam prefix's processes; the next setup resumes from the marks.

### 3.2 Q-15: the environment, one command builder

Every process of the Steam setup (wineboot, winecfg, reg, the installer, `steam.exe` in all its uses, wineserver) is built by one function in `adapters/steam/command.rs`:

- program: the absolute path of the engine's own `bin/wine` (or `bin/wineserver`), started with `std::process::Command` directly. Never `/bin/sh`, `/usr/bin/env`, `/usr/bin/nohup`, `open`, `osascript` or anything under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`: SIP removes `DYLD_*` from those (RULE-WINE-21, DE confirmed (machine)).
- environment: `engines::env_for(paths, wine)` (gives `DYLD_FALLBACK_LIBRARY_PATH=<bundle>/lib:<bundle>/lib/external:/usr/lib`), `machine_env(apple_silicon, translated, Some(SIKARUGIR))` (`WINEMSYNC=1`, `ROSETTA_ADVERTISE_AVX` where it applies), `WINEPREFIX=<data>/native/steam/prefix`, `WINEDEBUG=-all` (the `VURETRO_WINEDEBUG` override kept), `WINEDLLOVERRIDES=mscoree,mshtml=`. The overlay is **not** disabled by default (DE Q-22: only if G-1 shows a crash or black frames); if it must be, the override is `gameoverlayrenderer,gameoverlayrenderer64=d` on Steam's own environment, which games inherit (both DLL names exist, RULE-WINE-36).
- arguments: built from a closed enum (`SteamArg::Silent`, `AppLaunch(u32)`, `Shutdown`, `Uninstall(u32)`, `None`); there is no variant that can carry `-login` or free text (REQ-STEAM-08). A test asserts no built command line contains `-login` and every one has `DYLD_FALLBACK_LIBRARY_PATH` and `WINEPREFIX`.
- working folder: `prefix/drive_c/Program Files (x86)/Steam`.
- output: `logs/steam.log` (rotated to `steam.log.1` when Steam starts, each capped at 1 MiB; a Play writes its first line after the start; ruling 2026-12-23, r9) for `steam.exe`; `logs/steam-setup.log` for setup steps.

### 3.3 Q-12: engine and INST-ENGINE-1

`fn steam_wine(paths) -> Result<PathBuf, SteamIssue>` = `engines::locate_or_fetch(paths, Some(engines::SIKARUGIR), log)`, the only place the Steam path gets a Wine. It never calls `engine_for`, `resolve_wine`, a profile or `Settings`. INST-ENGINE-1 (installs and Play may pick different engines for a DXMT profile) is about imported games and is **not** a prerequisite: the Steam path has no profile, and a test pins that setup, start, launch and shutdown all use the same `bin/wine`. If the pinned Sikarugir changes in a later app version, `state.json` keeps the old `engine` key; the prefix is reused and Wine updates it on the next start (`wineboot -u`, automatic). The risk that a new engine breaks Steam's window is in section 11.

PFX-WINVER-1 does not block either: the Steam plan sets Windows 10 itself (step 4) and runs no `vcrun2015`.

## 4. The Steam supervisor (Q-14, Q-05, REQ-STEAM-09, -14, -19, -26)

### 4.1 States

`SteamState` (core): `unavailable` (not macOS), `notSetUp`, `incomplete` (marks missing or newer `version`), `settingUp`, `stopped`, `starting`, `signedOut` (running, not signed in), `ready`, `stopping`.

State is derived from the probe each time it is asked; there is no long-lived child handle to trust. This also adopts a Steam left running by a vuretro that crashed: at the next start the probe finds it, and it is shut down at the next quit like any other.

### 4.2 The probe (no credentials read)

`probe.rs`, one call = one snapshot:

1. *(Superseded by ADR-011 and "Revision 2026-12-22 (G-1 B2)": no environment is read; a process is the prefix's when it holds the prefix's Wine server directory open. Kept as the record of the design.)* Processes: `sysinfo::System::refresh_processes_specifics` with command line and environment (the `system` feature already enabled, read in `Cargo.toml`). Keep the processes of the current user whose environment holds `WINEPREFIX=<data>/native/steam/prefix`. Each is classified by its command line (case-insensitive, both the Windows form `C:\...` and the Unix form `.../drive_c/...` accepted): `steam.exe`, `steamwebhelper.exe`, a game (program under a known `steamapps\common\<installdir>\`), or other. Cost target ≤ 20 ms (section 9). **[G-1]**: that Wine processes of Sikarugir show the Windows program in their command line and carry `WINEPREFIX` in their environment is doc/knowledge, not seen; the E1 report says `steam.exe` and the helpers were visible by PID, which supports it. **Superseded by G-1 (see "Revision 2026-12-22 (G-1 B2)", ADR-011 Accepted): neither the environment nor a Unix program path is visible on Sikarugir 10.0.** Fallback if the environment is not readable: a process whose program, in Unix form, is under `<prefix>/` (compared by whole path components). **A Windows-form command line alone never makes a process ours** (it is the same in every Wine prefix), and the earlier "wineserver of the prefix, then every process by command line" fallback is withdrawn (TA-REVIEW-STEAM-1-S3, M3). If G-1 B2 shows neither rule can be read, Play cannot follow the game safely: stop and report (section 11), no weaker fallback. Once a process is ours, `steam.exe` and `steamwebhelper.exe` are told by name **before** the game-folder test, so Steam is never "the game"; a probe without a game (Steam alone) classifies nothing as the game.
2. Signed in, only when asked (Ready wait in setup or Play, never while idle): `wine reg query "HKCU\Software\Valve\Steam\ActiveProcess" /v ActiveUser` through the command builder, bounded 5 s. Signed in = a DWORD other than 0. The value is parsed in memory, compared with 0 and dropped; it is never logged or stored (it is the account's ID, RULE-WINE-29). The live query is used, not `user.reg`, because Wine writes the `.reg` files with a delay (RULE-WINE-30, hypothesis, measured at G-1 B0). `ActiveProcess\pid` is **not** used: it stays after Steam is killed (RULE-WINE-29, DE confirmed (read)). `ActiveUser` is `0` with no login (DE confirmed (read)); that it turns non-zero after sign-in is documentation, checked at G-1 B0. Fallback if G-1 shows it is not set: "signed in" = Steam's main process alive and `steamwebhelper.exe` alive for 10 s **and** the file `Steam/config/loginusers.vdf` exists (existence and modification time only, its content never opened). This fallback is weaker (a saved but expired login looks signed in); the Play path then still has the game-start limit as a guard.

Files vuretro never opens (REQ-STEAM-08): everything under `Steam/config/` (`loginusers.vdf`, `config.vdf`, `local.vdf`), `ssfn*`, `Steam/userdata/`, Steam's `logs/`. Files it reads: `steamapps/libraryfolders.vdf`, `steamapps/appmanifest_*.acf`, and `system.reg` (one line, at setup). A review checklist item and the sentinel test (section 10) enforce it.

**The guard (revision 2026-12-22, D5).** Every file the Steam adapter opens goes through one function, `guard::is_credential(path, steam_root) -> bool`, and a file it refuses is never opened. `steam_root` is the Steam install root, `<data>/native/steam/prefix/drive_c/Program Files (x86)/Steam`, passed in (never guessed from the path). Exact rule:

1. **Compare case-folded.** Every path component, of `path` and of `steam_root`, is compared after Unicode lowercasing (`str::to_lowercase`). APFS ignores case by default, so `Config/LoginUsers.VDF` is the same file as `config/loginusers.vdf`; on a case-sensitive volume folding refuses more, never less. The paths are compared component by component, never as strings (so `.../Steamapps` is not "under" `.../Steam`).
2. **Refuse odd paths.** A `path` that holds a `..` component, or that is not absolute, is refused. The reader (`read_text`/`read_bytes`, not the pure name check) also refuses a `path` whose last component is a symbolic link (`symlink_metadata`, before opening) (a link named `libraryfolders.vdf` cannot lead to `config/loginusers.vdf`).
3. **Names, anywhere.** Refused when the file name, folded, is `loginusers.vdf`, `config.vdf`, `local.vdf` or `localconfig.vdf`, or starts with `ssfn`. These names hold Steam's login data; no file the adapter needs has one of them, so refusing them anywhere costs nothing.
4. **Folders, only relative to the Steam root.** When `path` is under `steam_root` (folded, component-wise prefix), take the components after the root: refused when the first of them, folded, is `config`, `userdata` or `logs`. Paths that are not under `steam_root` are never refused by this rule.
5. Everything else is allowed.

So `<root>/Config/LoginUsers.VDF`, `<root>/USERDATA/123/config/localconfig.vdf`, `<root>/logs/connection_log.txt` and `<root>/SSFN1234` are refused; `<root>/steamapps/libraryfolders.vdf`, `<root>/steamapps/appmanifest_10.acf`, `<root>/steamapps/common/<game>/config/settings.ini`, `<root>/steamapps/common/<game>/logs/x.txt`, `<data>/native/steam/state.json`, `<data>/native/steam/prefix/system.reg`, and any path of a data folder that itself sits under a folder named `Steam/config` or `logs` (for example `/Users/x/Steam/logs/vuretro-data/native/steam/state.json`) are allowed. The current reader matches the pair "`steam` then `config|userdata|logs`" anywhere in the path; that over-matches a data folder or a game installed in a folder named `Steam` and is replaced by rule 4.

**Hard links (revision 2026-12-22, D5b).** The guard works on paths. A hard link `steamapps/appmanifest_<n>.acf` that shares its file with `config/loginusers.vdf` has an allowed path, and the reader opens it (the Tester showed this in the slice 2 round). No path rule can see that, and comparing device and inode with Steam's login files would mean looking up paths under `config/` and `userdata/` (which the rule forbids) for an open-ended set of files (`ssfn*`, per-user folders). That option is rejected. The guarantee for this case is the one below, and the risk is **accepted** for these reasons:
- **Who can make the link:** only a program running as the person, in practice a Windows program inside the Steam prefix. Such a program can already read the login files itself. The guard protects against vuretro reading or leaking them by mistake, not against a hostile program the person runs.
- **What leaves memory (the guarantee):** from a manifest, only the fields `appid`, `name`, `installdir`, `StateFlags` and `SizeOnDisk` of the top-level `AppState` block. From `libraryfolders.vdf`, only the `path` values of the top-level `libraryfolders` block. A manifest whose top-level `appid` differs from its file name is dropped whole. Steam's login and config files have other top-level blocks (`users`, `InstallConfigStore`, `UserLocalConfigStore`; `ssfn*` is binary). A hard link to them therefore parses to nothing that is used, and its text is dropped when the read returns (doc/knowledge; confirmed on real files at G-1 B0).
- **What is never logged or sent:** the Steam reader writes nothing it read to any log, event or error. A `VdfError` carries no text, and a skipped file is skipped without a message. Any later log line about a skipped file may name the file, never its content.
- **Hardening (should-fix, cheap):** on Unix, the reader refuses a regular file whose link count is above 1 (`std::os::unix::fs::MetadataExt::nlink`). It reads the count from the open file (`File::metadata` after `open`, together with the existing size cap), so the check covers the file actually read. Steam does not write its manifests as hard links (doc/knowledge), so a refused manifest costs one game not listed, which a reinstall in Steam fixes. On Windows builds the reader has no Steam prefix to read, so no check is needed there.

### 4.3 Start, Open Steam, Ready

| Action | What runs | Notes |
|---|---|---|
| Start for Play | `steam.exe -silent` | with a saved login Steam stays in the tray (doc/knowledge, RULE-WINE-19); without one Steam shows its sign-in window anyway **[DE Q-23]** |
| Open Steam (REQ-STEAM-14) | not running: `steam.exe` (no flag, the main window shows); running: `steam.exe` again with no flag | a second `steam.exe` hands the request to the running client and exits (doc/knowledge); no keystroke, click or Accessibility call. The window may then also be brought forward with `NSRunningApplication.activate` for the pid of `steam.exe` (the same API `front.rs` uses for games), never with osascript |
| Ready wait | probe every 2 s; `reg query` every 2 s once `steam.exe` is up | ends `ready`, or `signedOut` past `READY_LIMIT`, or `steamDidNotStart` |

A start counts as failed (`steamDidNotStart`) when `steam.exe` is not seen within `EARLY_END` = 10 s of the start, or, once it was seen, when it has been unseen for `EARLY_END` in a row (a self-update re-executes Steam and may leave a gap of several probes; measured at G-1 B3), or the spawn itself fails (the `dyld` case shows in `steam.log`). No automatic restart: a crash leaves the state `stopped`, and the next Play or Open Steam starts it again (opinion: a restart loop on a client that keeps crashing would hide the failure).

### 4.4 Lifecycle (D-Q05)

- vuretro start: one probe on a background thread (≤ 30 ms); Steam is **not** started.
- Started by: Open Steam, Play on a Steam game, the end of setup.
- Kept running after a game ends and after Stop (REQ-STEAM-19). Steam idle holds no lock and adds no play time (section 6).
- The supervisor thread (`src-tauri/src/steam_watch.rs`) calls `App::steam_tick()` every 10 s while Steam runs or setup runs, every 60 s otherwise; it emits `steam-state` on a change and `steam-games-changed` when the manifests changed (section 5.3).
- **Sign-in after setup (revision 2026-12-22, open question of the test plan): yes, the setup dialog moves from "sign in" to "ready" by itself.** Mechanism: when `setup_steam` resolves `signedOut`, the app opens a *sign-in watch*: while it is open, each `steam_tick` (every 10 s) also runs the signed-in check of 4.2 (`reg query ... ActiveUser`, bounded 5 s). The first time it answers "signed in", the state becomes `ready` and `steam-state` is emitted; the dialog (and the menu row) listen to `steam-state` and show "ready" (screen spec 2.2, line 73). The watch closes on `ready`, when Steam is no longer running, or `SIGN_IN_LIMIT` (600 s) after setup resolved; after that the state stays `signedOut` until the next Play or Open Steam rechecks it (no `reg query` while idle, 4.2). Cost: one Wine process every 10 s for at most 10 min, once per setup. **Slices:** the dialog's listening to `steam-state` is slice 1; the signed-in check, and so the watch, come with slice 3 (they need the `reg query` adapter and G-1 B0's confirmation of `ActiveUser`). Until slice 3, `setup_steam` resolves `signedOut` whenever Steam's UI is up and the dialog stays on "sign in", which the screen spec already allows. If G-1 shows `ActiveUser` cannot be used, the weaker fallback of 4.2 drives the same watch.

### 4.5 Shutdown on quit (REQ-STEAM-26)

`main.rs` keeps the `App` and adds a `RunEvent` handler. On the first `ExitRequested` while the probe shows Steam processes: `api.prevent_exit()`, hide the windows, and on a thread run `App::steam_shutdown()`: `steam.exe -shutdown` (bounded 10 s for the hand-off process), wait for `steam.exe` to end up to 15 s (`quit_steam_wait()` = 35 s less the other bounds, at most 20 s), then `wineserver -k` for the Steam prefix (bounded 2 s), then `wineserver -w` up to 5 s; set a flag; `app.exit(0)`. When a setup runs, it is stopped first and given up to 3 s to let go of its claim, inside the same 35 s (as built in slice 1 r2, accepted 2026-12-22). The second `ExitRequested` (with the flag set) is let through. Total worst case 35 s (3 + 10 + 15 + 2 + 5); nothing else waits. If Steam processes are still listed after that, the log says so (the person's Activity Monitor check R-4 covers it). A Steam game still running at quit is ended with Steam (opinion: the same as closing the app with any game open today).

A vuretro killed by force leaves Steam running until the next vuretro start (adopted, 4.1) and quit. That is a known limit.

## 5. Q-13: Steam games in the library

### 5.1 Reading the manifests

- `prefix/drive_c/Program Files (x86)/Steam/steamapps/libraryfolders.vdf`: the list of library folders (Windows paths). Each is mapped to a Unix path through `prefix/dosdevices/<letter>:` (only `c:` exists; anything that does not resolve inside the prefix is skipped). The Steam folder itself is always included.
- In each library: every `steamapps/appmanifest_<appid>.acf`. Fields used: `appid`, `name`, `installdir`, `StateFlags`, `SizeOnDisk`, `BytesToDownload`, `BytesDownloaded`. Only `steamapps/libraryfolders.vdf` is read, never the copy newer clients also write under `config/` (that folder stays unread, 4.2). Format: documentation (DE Q-21), confirmed on real files at G-1 B0.
- Rules (`core::steam`, pure, RULE-WINE-32): **not listed** without `StateFlags` bit 4; **listed and playable** with bit 4 and none of `2 | 256 | 512 | 1024 | 1048576 | 2097152 | 4194304`; **listed, not playable** ("updating") with bit 4 and one of those; a manifest whose file name app ID differs from `appid` is ignored; a game seen in two library folders is listed once.
- Not games (hidden): app IDs in `crates/library/data/steam_hidden.json` (228980 Steamworks Common Redistributables, 250820 SteamVR, and the Linux-only runtime IDs at no cost), plus names containing `Redistributable`, `Dedicated Server` or `SDK` (DE Q-21). The app type in Steam's binary `appcache/appinfo.vdf` is the reliable mark; reading it is a later item (it needs a binary VDF reader).
- The reader is our own KeyValues text parser (quoted keys and values, nested `{}`, `//` comments, escapes `\\ \" \n \t`; depth and size limits: 64 levels, 1 MiB per file). Malformed files are skipped, never fatal.

### 5.2 Identity, play time, covers (no migration)

- Key: `steam:<appid>` with the app ID in decimal (`steam:1234560`). It is used as `GameView.path`, as the `library.json` key (play time, last played, favorite, tags, custom name), and as the `game` of a quick exit. The same pattern exists for native games (`native:<id>`, read in `launch_native`). Old files are not touched; a `library.json` without such keys loads as today. **No migration.**
- Covers: `paths.cover_file(Path::new("steam:1234560"))` gives `covers/steam_1234560.png` (the existing sanitising maps `:` to `_`); `.art` and `.icon` follow. No clash with a ROM unless a file is literally named `steam_<digits>`.
- Cover art in S1: none from Steam; the tile shows the title like any game without art. Using Steam's own cached art (`appcache/librarycache/...`, whose layout changed in 2024, doc/knowledge) costs about half a day plus a layout check **[G-1]**; I recommend it stays in S2 as the spec says. The exe-icon mechanism (`PcArt`) does not apply to Steam keys (it reads `.pcgame` entries) and is skipped for them.
- Removed in Steam: the entry disappears at the next detection; its `library.json` record stays (play time kept, REQ-STEAM-13). `remove_one` is never called for a Steam key.

### 5.3 When detection runs

- In every `overview()` (app start, refresh, after a game ends, after any library change the page already reloads for). Cost target ≤ 20 ms for 200 manifests (section 9).
- While Steam runs, `steam_tick()` compares the newest modification time and the count of `appmanifest_*.acf` across library folders with the last one seen; on a change it emits `steam-games-changed` so the page calls `get_overview` again. A download in progress rewrites its manifest, so the event also comes when a game finishes installing.

### 5.4 GameView additions (snake_case like the rest of `GameView`)

```rust
pub struct GameView {
    // ... existing fields unchanged ...
    /// Where the game comes from when it is not a file of the library: "steam"; None otherwise.
    pub source: Option<&'static str>,
    /// For a Steam game: its app ID and whether Steam has finished installing it.
    pub steam: Option<SteamEntry>,
}
pub struct SteamEntry { pub app_id: u32, pub playable: bool }
```

A Steam game has `system: "windows"`, `path: "steam:<appid>"`, `title` = the manifest's `name` (or the person's custom name), `size` = `SizeOnDisk`, `imported: false`, `blocked: None`, `identified: false`. A game Steam is still downloading for the first time (no bit 4) is not listed at all; a game that is installed but updating is listed with `steam.playable = false` and must not be playable; whether that one is shown greyed or hidden is the Designer's (spec REQ-STEAM-12). Steam games are listed only when the Windows system is enabled (the existing `game_views` filter).

## 6. Q-10: Play, following the game, Stop, lock, play time

### 6.1 Mechanism

`-applaunch <appid>` sent to the running client with a second `steam.exe` process (`wine steam.exe -applaunch <appid>`), which hands the request over and exits (doc/knowledge). `steam://rungameid/<appid>` is the same request through Steam's URL handler and is the fallback if G-1 shows `-applaunch` misbehaves. Running the game's program directly with Steam up is not used: it skips Steam's first-run steps (redistributables, cloud sync) and SteamStub games relaunch through Steam anyway **[DE Q-27]**. G-1 item 4 tests `-applaunch`.

### 6.2 Sequence (`App::play_steam_game(key, log)`)

```
page --play_steam_game(key)--> shell --> App::play_steam_game
  1. parse key; SteamHost present; state is not settingUp/notSetUp   -> else SteamIssue
  2. manifest says installed                                        -> else notInstalled
  3. begin(title, Some(key), reports=false, spawn = || host.launch(appid, &stop_requested, log))
       slot taken here (REQ-STEAM-17: one open game from Play on)
       host.launch:
         a. Steam not running -> start with -silent; log LINE_STEAM_STARTING
         b. wait Ready: probe + reg query every 2 s
              running, signed out -> log LINE_STEAM_SIGN_IN once ("sign in in Steam's window"), keep waiting up to SIGN_IN_LIMIT
              not running/ready within READY_LIMIT -> notReady; steam.exe ended early -> steamDidNotStart
         c. run `steam.exe -applaunch <appid>` (hand-off process, bounded 30 s); log LINE_STEAM_LAUNCHING
         d. wait until the probe sees a process under the game's install folder, up to GAME_START_LIMIT -> else gameDidNotStart
         e. return SteamGameProcess { appid, install dir, first_seen }
       every wait checks stop_requested -> cancelled (the slot is freed by begin's error path)
  4. Running.program_dir = install dir (quick-exit cause reads the folder, as today)
shell: watch(running) exactly as for any game -> game-event (none) -> game-exited {quickExit}
```

The waits are reported with the existing `pc-preparing` lines and `pc-prepared` (the spec: "the setup card of the existing Windows launch path is used for these waits"). The lines are constants in `core::steam` whose text is the Designer's.

### 6.3 `SteamGameProcess` (adapter) and the follow rules (core, pure)

- `poll()`: at most one probe per `FOLLOW_PROBE` = 2 s (between probes it returns the last answer, so `watch`'s 100 ms loop costs nothing). The game is "alive" while at least one process of the Steam prefix has its program under `<library>/steamapps/common/<installdir>/`. Before anything runs, the install folder is resolved (links followed, `..` refused) and must lie inside the Steam prefix and end in `steamapps/common/<name>`, else Play is refused (`other`); a library on another drive letter is allowed when that `dosdevices/<x>:` resolves inside the prefix, and the game's Windows-form path is then matched with that letter as well as `C:` (TA-REVIEW-STEAM-1-S3, M2, r2). It has ended when none has been seen for `END_DEBOUNCE` = 5 s (a launcher that re-executes the game, or a game that restarts itself, is not an end). Then `poll()` returns `Exit { success: true, code: None, detail: "" }`.
- `ran_for()`: new default method on `GameProcess` (`fn ran_for(&self) -> Option<Duration> { None }`), additive, internal (no IPC). `App::watch` uses it, when present, for the quick-exit run time, and `finish` for play time; every other process keeps `started.elapsed()`. So the 2 s probe and 5 s debounce add nothing to play time, and a game that dies at 4 s is a quick exit (15 s rule, ADR-007).
- **What `ran_for` measures (revision 2026-12-22, D4):** `ran_for = first_unseen - first_seen`, where `first_seen` is the time of the first probe that saw a game process (step d of 6.2), and `first_unseen` is the time of the first probe that saw none, at the start of the debounce that ended the game (if a process reappears within the debounce, `first_unseen` is cleared and taken again later). Not `last_seen - first_seen`: both ends of that are late or early in the same direction and it under-measures by up to two probe intervals (up to 4 s). Not "from the launch": that adds Steam's own preparation (redistributables, cloud sync, up to `GAME_START_LIMIT` = 180 s), so a game that crashes at once after a long preparation would never be a quick exit, and play time would count Steam's work. With both ends taken at the probe that first sees the change, each end is late by less than one `FOLLOW_PROBE` (2 s), the same way, so **the error is within ±2 s** (strictly: `|ran_for − true run time| < FOLLOW_PROBE`). Consequence, accepted: a game that truly runs ≤ 13 s always gets the quick-exit card, one that runs ≥ 17 s never does, and one between 13 and 17 s may go either way. The 15 s threshold is itself a rule of thumb (ADR-007), the card only offers help, and a finer probe (1 s) would double the in-game cost (section 9) for a 2 s band; so the band is accepted, not narrowed. Play time uses the same value (error ≤ 2 s per session).
- `stop()`: the Unix PIDs of the game's processes (from the last probe, re-checked) get SIGTERM, then SIGKILL after 3 s, by PID only (no `pkill`). No `wineserver -k`: Steam keeps running (REQ-STEAM-19, D-Q05).
- `wait()`: nothing to clean up. There is no stop command (`NativeSpec.stop` is not used for this path).

### 6.4 Relation to PC-HANDOFF-1 and ADR-007

- PC-HANDOFF-1 (the app runs `wineserver -k` when the started `wine` ends, killing a handed-off game) **does not block STEAM-1**: on this path the process the app follows is the game itself, found by its folder, and the end of a game never runs `wineserver -k`. The hand-off process (`steam.exe -applaunch`) is not watched as the game. PC-HANDOFF-1 stays a separate item for imported games (and becomes relevant again for S3, imported games that need Steam).
- ADR-007 is unchanged: `game-exited` keeps its payload. A Steam game's quick exit has `game = "steam:<appid>"`, so the page knows it was started through a running Steam and the Designer can drop the "start the Steam client" wording (REQ-STEAM-20) without a payload change. The cause will usually be `unknown`: a game started by Steam does not write to `native.log`, and an owned game has no OnlineFix files.
- Play time (REQ-STEAM-16): `track = steam:<appid>` and `ran_for()` → only the game's own time. Steam alone never enters `begin`, so it adds nothing to any game and holds no lock (REQ-STEAM-17).
- Window to the front: `front::raise_wine_game` must not run for a Steam game (it would raise Steam's window, a Wine app too); a variant that raises by the game's PID is allowed if the Designer wants it (opinion: skip in S1).

### 6.5 Time limits (Q-17; values to confirm with the DE)

| Limit | Value proposed | Basis |
|---|---|---|
| `FIRST_START_LIMIT` (setup: first start to login UI) | 300 s | E1: about 70 s with the first client update (DE confirmed (machine)); the DE proposes 120 s; I keep 300 s for slower networks (the client update is a few hundred MB; opinion) |
| `READY_LIMIT` (Play: start to Ready, saved login) | 210 s | DE Q-23: 90 s for a warm start plus 120 s when Steam updates itself at start; one value, so Steam's logs need not be read to see an update; measured at G-1 B3 |
| `SIGN_IN_LIMIT` (Play: waiting for the person to sign in) | 600 s | typing, Steam Guard or the QR code on a phone (opinion) |
| `GAME_START_LIMIT` (after `-applaunch`, until a game process is seen) | 180 s | Steam runs first-time redistributable installers before some games (doc/knowledge) |
| `EARLY_END` (Steam counted as not started) | 10 s | opinion; same order as the quick-exit rule. Rule (4.3): never seen within 10 s of the start, or unseen 10 s in a row after it was seen |
| `FOLLOW_PROBE` / `END_DEBOUNCE` | 2 s / 5 s | cost vs accuracy (section 9); `ran_for` error < `FOLLOW_PROBE`, quick-exit band 13-17 s accepted (6.3, revision 2026-12-22) |
| Shutdown (quit) | 3 s for a running setup to let go + 10 s hand-off + 15 s for Steam + 2 s `wineserver -k` + 5 s `wineserver -w` = 35 s (slice 1 r2); Remove Steam uses 20 s for Steam and 10 s `wineserver -w` (nobody is quitting) | opinion; measured at R-4 |
| Installer run (`/S`) | 120 s | E1: it returned at once |
| `wine reg query` | 5 s each | bounded; a hung query is killed |

All live as constants in `core::steam` and are injectable for tests (the `with_launch_grace` pattern).

## 7. Interfaces

### 7.1 Tauri commands (new; all available on every build, answering `unavailable`/`notMac` off macOS)

| Command | Arguments | Reply | Notes |
|---|---|---|---|
| `steam_status` | none | `SteamStatus` | fast (one probe, no `reg query`) |
| `setup_steam` | none | `Result<SteamStatus, SteamIssue>` | long; emits `steam-setup-progress`; resolves after step 7 with state `signedOut` (or `ready` if a login was already saved and the signed-in check exists, slice 3); after a `signedOut` resolution the sign-in watch (4.4) emits `steam-state` with `ready` when the person has signed in |
| `cancel_steam_setup` | none | `()` | returns at once; the running setup rejects `cancelled` within the bounds of 3.1 (≤ 1 s in a download or unpack, ≤ 2 s in the `windows10` and `install` Wine steps or the first-start wait; the `prefix` step only when it returns) |
| `open_steam` | none | `Result<(), SteamIssue>` | start or bring forward |
| `steam_space` | none | `{ bytes: number }` | slow (walks the folder): on a thread |
| `remove_steam` | none | `Result<{ freed: number }, SteamIssue>` | refuses `busy` while a Steam game plays or setup runs |
| `play_steam_game` | `{ key: string }` | `Result<(), SteamIssue>` | same flow as `launch_game` afterwards (`pc-preparing`, `pc-prepared`, `game-exited`); `api.launchGame(path)` routes a `steam:` path here, so every Play button works unchanged |
| `steam_uninstall_game` | `{ key: string }` | `Result<(), SteamIssue>` | D-Q04: starts Steam if needed, then `steam.exe steam://uninstall/<appid>`; Steam asks the person |

Payloads (camelCase, like the newer payloads `Exited` and `Prepared`):

```ts
type SteamStatus = {
  available: boolean;                // false on Windows and Linux builds (REQ-STEAM-01)
  state: "unavailable" | "notSetUp" | "incomplete" | "settingUp" | "stopped"
       | "starting" | "signedOut" | "ready" | "stopping";
  games: number;                     // installed Steam games found (0 when not set up)
};
type SteamIssue = {
  kind: "notMac" | "busy" | "notSetUp" | "noSpace" | "engineDownload" | "installerDownload"
      | "installerUnverified" | "installFailed" | "steamDidNotStart" | "noWindow"
      | "notReady" | "notSignedIn" | "notInstalled" | "gameDidNotStart" | "cancelled" | "other";
  needed?: number; free?: number;    // bytes, only for "noSpace"
  log: string | null;                // full path of the log to show, when there is one
  logShown: string | null;           // the same with the home folder as "~" (shown_path of launch.rs)
};
```

No raw Wine, Steam or MoltenVK line, exit code or hash is ever in a payload (REQ-STEAM-24); details go to `steam.log` / `steam-setup.log`. `cancelled` means the person stopped it: the page shows nothing.

### 7.2 Events (new)

| Event | Payload | When |
|---|---|---|
| `steam-setup-progress` | `{ step: "space" \| "engine" \| "prefix" \| "windows10" \| "download" \| "install" \| "firstStart", percent: number \| null }` | at the start of each step; `percent` for the two downloads (engine, installer), at most 4 per second (ADR-004 throttling) |
| `steam-state` | `SteamStatus` | when the supervisor sees the state change |
| `steam-games-changed` | `null` | when the manifests changed (5.3); the page reloads the overview |

Existing events reused for Play: `pc-preparing` (lines `LINE_STEAM_STARTING`, `LINE_STEAM_SIGN_IN`, `LINE_STEAM_LAUNCHING`), `pc-prepared`, `game-exited` (unchanged, ADR-007).

### 7.3 Port `SteamHost` (core, every method has a default "this build has no Steam" body)

```rust
pub trait SteamHost: Send + Sync {
    fn status(&self) -> SteamStatus;                                   // one probe, no reg query
    fn setup(&self, cancel: &AtomicBool, progress: &(dyn Fn(SetupStep, Option<u8>) + Sync))
        -> Result<SteamStatus, SteamIssue>;
    fn open(&self) -> Result<(), SteamIssue>;
    fn games(&self) -> Vec<SteamGame>;                                 // manifests, cheap
    fn games_stamp(&self) -> Option<(u64, usize)>;                     // newest mtime, count
    fn signed_in(&self) -> Option<bool> { None }                       // bounded `ActiveUser` check, compared with 0 in the adapter
    fn launch(&self, game: &SteamGame, stop: &AtomicBool, log: &dyn Fn(&str))
        -> Result<Box<dyn GameProcess>, SteamIssue>;                  // the game already checked by the use case (installed, playable)
    fn uninstall(&self, app_id: u32) -> Result<(), SteamIssue>;
    fn space(&self) -> u64;
    fn remove(&self) -> Result<u64, SteamIssue>;
    fn shutdown(&self);                                                // bounded, section 4.5
}
pub struct SteamGame { pub app_id: u32, pub name: String, pub install_dir: PathBuf, pub size: u64, pub installed: bool }
```

`GameProcess` gains `fn ran_for(&self) -> Option<Duration> { None }` (default body: no adapter or fake breaks).

Amended 2026-12-22 (TA-REVIEW-STEAM-1-S3, seam 2): `launch` takes the `SteamGame` the use case has already found and checked (one manifest read, the `playable` refusal in the core); `signed_in` is added with a default body. The use case derives "can play" from `status()` and the claim, and the game from `games()`; no other method is added. Internal port only: no IPC, stored format or ADR change.

### 7.4 Stored data

- New: `<data>/native/steam/state.json` v1 (2.2). DATA-DICTIONARY gets a section on acceptance.
- `library.json`: keys `steam:<appid>` (additive meaning of the key; no format change).
- No setting is added: nothing to configure (AGENT.md). An override of Steam's engine is a later item (spec REQ-STEAM-04).

### 7.5 What the UI receives (for the Designer's screen spec)

- From `get_overview`: Steam games among the Windows games, with `source: "steam"`, `steam: {app_id, playable}`, title from Steam, size, play time; `imported: false`.
- From `steam_status` and `steam-state`: whether to show the one Steam entry point (`available`), and the state to show (not set up, incomplete, setting up, stopped, starting, signed out, ready). `games` for a count.
- From `setup_steam` and `steam-setup-progress`: the step and, for downloads, a percentage; the end state (`signedOut` → "sign in in Steam's window").
- From `steam_space`: bytes for the space line and the Remove confirmation; `remove_steam` returns the bytes freed.
- From `play_steam_game`: the same launch card lines as a Windows game (`pc-preparing` with three new constant lines), then `game-exited`; failures as `SteamIssue.kind` (closed list above) with a log path. A quick exit of a Steam game is recognisable by `game` starting with `steam:`.
- Technical constraints to pass to the Designer through the PM: (1) vuretro cannot tell that Steam's window is visible or black, only that Steam's UI process runs (Q-19); (2) Remove Steam also deletes saves kept inside the prefix (2.3); (3) Stop while waiting for sign-in cancels the launch (`cancelled`), so a Stop or Cancel control on the waiting card is possible; (4) the waits can last minutes (6.5).

## 8. Q-16: per-game renderer and known fixes in a shared prefix

Games started by Steam are children of `steam.exe` and inherit its environment, so the app cannot give one game `WINEDLLOVERRIDES` or `DXVK_*`/`MVK_*` variables without giving them to Steam and every other game. What is possible later (S2), and not in the MVP:

- Wine's per-program registry keys `HKCU\Software\Wine\AppDefaults\<game.exe>\DllOverrides` (per program name, in the shared prefix), set by the app from `pe_info` (the renderer choice) and `game_fixes.json`;
- the renderer's DLLs then need a place Wine loads them from for that program only; putting them in `system32` would also change Steam's own web helper. That needs a spike.

MVP: every Steam game runs with Sikarugir's default renderer (wined3d; DXMT is not available because it needs an engine copy, which would also change Steam). The Domain expert records which games were tried (spec REQ-STEAM-21).

## 9. Performance budget

| Item | Budget | How it is measured |
|---|---|---|
| vuretro start | no Steam work on the main thread; one probe on a background thread ≤ 30 ms | `steam.log` line with the probe time; Tester reads it |
| `get_overview` with Steam | + ≤ 20 ms for 200 manifests | a test that builds 200 fixture manifests and times `games()` (ignored by default, run by the Tester once); on a real Mac the overview time before/after at R-2 |
| Idle Steam, vuretro's own cost | ≤ 0.1 % of one core (one probe every 10 s, no `wine` process spawned) | Activity Monitor, vuretro's CPU over 5 min with Steam idle (R-3, manual) |
| While a Steam game runs | ≤ 1 % of one core (one probe every 2 s; once the game is steady, a liveness check of its known PIDs every 2 s and a full probe every 10 s; no `reg query`). Probe time: a warm probe (nothing new to walk) ≤ 20 ms in release, measured by `real_probe_timing`; a probe that first sees new processes ≤ 50 ms (ruling 2026-12-23, r9) | 5 min window of the app's CPU time (`ps -o time=`), release build, warm Play; the `steam.log` stats line gives the slowest probe |
| Ready wait | one `reg query` (a Wine process, about 0.3-1.5 s, opinion) every 2 s, only while waiting | `steam.log` durations |
| UI | 60 fps unaffected: every Steam command runs off the UI thread; events at most 4/s | the Designer's screens; no UI work per probe |
| Stop setup (revision 2026-12-22, D1) | `setup_steam` rejects `cancelled` ≤ 1 s after Stop in a download or unpack, ≤ 2 s in the `windows10`/`install` Wine steps or the first-start wait, at the end of the `prefix` step (3.1); the dialog closes at once whatever the backend does | unit tests with a fake download that blocks per chunk and a fake clock (section 10); on a real Mac, Stop during the engine download at R-1 and the `steam-setup.log` time between "stop asked" and "setup stopped" |
| Setup | network-bound: engine 219 MB once (already fetched on this Mac), installer 2.4 MB, client update by Steam (E1: about 70 s) | `steam-setup.log` step times; R-1 |
| Disk | about 2.2 GB for the setup (E1, one prefix) plus games | `steam_space` |
| Memory | Steam's own CEF processes are Steam's, not vuretro's; vuretro adds < 1 MB | Activity Monitor at R-3 records Steam's idle memory for the stakeholder (D-Q05 accepted the idle cost) |
| Quit | the window closes at once; the process ends within 35 s worst case | R-4 |

None of these numbers is measured yet.

**Which build the budgets apply to (ruling 2026-12-22).** Every time budget in this table applies to the **release build** (`--release`, the profile that ships), on the stakeholder's Apple Silicon Mac with the native toolchain. A debug build is not what the person runs: unoptimised `sysinfo` and parsing code can be 2-5 times slower (opinion).

Each ignored timing test asserts in two ways:
- the budget itself only when `cfg!(not(debug_assertions))`;
- in a debug build, a regression ceiling of 3x the budget (for example 60 ms for a 20 ms budget). The test always prints the measured value, so a debug run still catches a gross slowdown.

Run them by exact name: `cargo test --release -p <crate> <exact test name> -- --ignored --exact`.

Seen so far (debug):
- 200 real-shaped manifests: about 22 ms; release passes.
- One Play probe on a live Steam and game, 719 processes: 25.4 ms cold, 20.7 ms warm. The tie itself is 0.13 ms warm; the `sysinfo` refresh is the rest.

Before the slice 3 merge, the Tester runs `real_probe_timing` once in release with Steam and a game running. **Toolchain (ruling 2026-12-23):** the development Mac's Rust toolchain builds x86_64, which runs under Rosetta on Apple Silicon. A release x86_64 run that meets the budget counts as meeting it, because native arm64 is not slower (opinion; the probe's cost is mostly kernel calls, which Rosetta does not translate). A release x86_64 run that misses it is re-run as a native arm64 build (`--target aarch64-apple-darwin`) before any stop-and-report. The budget is judged on the architecture the packaged app is built for. Today that is the same x86_64 toolchain unless the release build says otherwise, and the PM records which one at the next release. If the warm probe is over 20 ms, or the in-game cost over 1 % of a core, that is stop-and-report.

At the slice 3 merge, the probe **must** use slice 1's persistent, narrow process table (TA-REVIEW-STEAM-1-S3, seam 5): one `System` kept between probes, command line and user read only once per new process (`OnlyIfNotSet`), no environment. When a PID's start time changes, its cached command line, its tie verdict and its classification are dropped. This is required, not optional, because the refresh is the only cost near the limit.

## 10. Test strategy (logic only; documentation is checked by reading, per the stakeholder)

Automated, no Wine, no Steam, no network (Engineer writes them first; Tester runs the scoped checks of CD-006):

| Area | Where | What |
|---|---|---|
| Key | `core::steam` unit | `steam:<appid>` round trip; rejects `steam:`, `steam:0`, `steam:abc`, `steam:99999999999`, `steam: 1` |
| Setup plan | `core::steam` unit | Sikarugir whatever the default engine; `windows10` after every winetricks step; resume from each `done` subset; `install` absent after a failed verification; dropped marks when `system.reg` is missing |
| Free space | `core::steam` unit | below `SETUP_NEEDS` → `noSpace` with both numbers; unreadable → go on |
| Installer verification | `adapters::steam::setup` unit with a fake download and a recording fake runner | wrong hash or over-size → `installerUnverified`, the runner never called, no file left in `drive_c/steamsetup` |
| Command builder | `adapters::steam::command` unit | program absolute and not under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`; env has `DYLD_FALLBACK_LIBRARY_PATH`, `WINEPREFIX` = the Steam prefix, `WINEDEBUG`; no argv contains `-login`; the same `bin/wine` for every action |
| Manifests | `adapters::steam::manifest` unit with hand-written fixtures | N complete + 1 first download (no bit 4) + 1 updating + 228980 + 1 named "... Dedicated Server" → N + 1 entries (titles right), the updating one with `playable: false`, the download, 228980 and the server absent; two library folders; a duplicate listed once; malformed and oversize files skipped; nesting limit |
| Follow rules | `core::steam` unit with fake snapshots and a fake clock | launcher ends at 1 s while the game runs 20 min → alive throughout; end after debounce; `ran_for` = first probe that saw none − first probe that saw one (a process seen at 0, 2, ..., 14 s and none at 16 s gives 16 s; a reappearance within the debounce clears `first_unseen`); game never seen → `gameDidNotStart` at the limit; not Ready → `notReady`; signed out then signed in → proceeds; stop flag → `cancelled` |
| Service | `crates/core/tests/service.rs` with a `FakeSteamHost` and `FakeProcess` | lock held from Play to end, including the Ready wait; Steam alone: no lock, no time (10 min Steam + 30 min game = 30 min); Stop ends the game and not Steam (fake records calls); `game-exited` once; quick exit at 4 s with `game = steam:<appid>`; `steam:` keys keep play time after the game disappears; a Steam key never reaches `remove_one` |
| Credentials | adapter test with a fixture prefix holding `config/loginusers.vdf`, `config/config.vdf`, `ssfn123` with sentinel strings | after status, games, setup resume, space and removal: no sentinel in `steam.log`, `steam-setup.log`, `library.json`, `settings.json`, `state.json`; the probe's `reg query` parser drops the value (unit) |
| Isolation and removal | adapter test | a fixture `~/Library/Application Support/Steam`-like folder (passed in as the home) byte-identical after setup-resume, play fakes and removal; removal refuses a symlinked `steam`, a missing `state.json`, a path that is not a direct child of `native/`; a link inside the prefix pointing outside is not followed (the outside file survives) |
| Shutdown order | adapter unit with a recording runner | `-shutdown` before `wineserver -k`; bounded |
| Stop setup (revision 2026-12-22, D1) | adapter unit with a fake download that yields chunks and a cancel flag | flag set after chunk N → `cancelled` before chunk N+2 is asked for, no partial file and no `.sikarugir-work` left, no `engineDownload`/`installerDownload` kind; existing callers of the shared download (no flag) unchanged; flag during a Wine step → `wineserver -k` for the Steam prefix recorded; marks done before the stop are kept |
| `state.json` first (revision 2026-12-22, D3) | adapter unit | after a setup that fails at `engine`, `prefix`, `windows10`, `download`, `install` or `firstStart`, `native/steam/state.json` exists and Remove Steam succeeds; a setup refused at `space` leaves no `native/steam/`; Remove accepts a folder holding only `state.json.tmp` or nothing; refuses a folder with other content and no `state.json`; setup refuses (`other`) such a folder and leaves it byte-identical |
| Guard (revision 2026-12-22, D5) | `adapters::steam::guard` unit, pure | refused: `<root>/Config/LoginUsers.VDF`, `<root>/CONFIG/config.vdf`, `<root>/userdata/1/config/localconfig.vdf`, `<root>/Logs/x.txt`, `<root>/ssfn123`, `<root>/SSFN9`, a `..` path; allowed: `<root>/steamapps/libraryfolders.vdf`, `<root>/steamapps/appmanifest_10.acf`, `<root>/steamapps/common/Game/config/a.ini`, `<root>/steamapps/common/Game/logs/b.txt`, `<data>/native/steam/state.json` with `<data>` = `/x/Steam/config/data` and `/x/Steam/logs/data`, `<prefix>/system.reg`; a symlink named `libraryfolders.vdf` pointing at `config/loginusers.vdf` is not read |
| Hard links (revision 2026-12-22, D5b) | `adapters::steam::library` unit, Unix | a hard link `appmanifest_7.acf` to a sentinel `config/loginusers.vdf` (top-level `users` block holding a sentinel account name) gives no game, and the sentinel is in no `GameView`, `steam-games-changed` payload, `SteamIssue` or log; with the `nlink` hardening: the hard-linked manifest is not read at all, and a normal manifest (link count 1) still is |
| Payloads | `src-tauri` unit | JSON of `SteamStatus`, every `SteamIssue.kind`, `GameView` with and without `steam` pinned; no raw line in any issue |
| Non-macOS | `cfg` unit in the shell | `steam_status().available == false`, commands answer `notMac` |
| UI | the Designer's component tests, mock routes (`#steam=notSetUp|settingUp|signedOut|ready|issue-<kind>`), ui-shots, `npm run build` | |

Needs a real Mac (the stakeholder signs in; the Domain expert and Tester cannot): G-1 (before the build), R-1..R-5 of the spec, plus: the probe sees `steam.exe`, `steamwebhelper.exe` and a game with `WINEPREFIX` in their environment; `ActiveUser` changes on sign-in and sign-out; `-silent` behaviour; the idle and in-game CPU budgets; `steam.log` holds no account name after a sign-in.

Scope of checks (CD-006): slices touching `crates/core` run fmt, clippy and tests of `vuretro-core` and its dependents (`vuretro-library`, `src-tauri`); `crates/library` only: that crate and `src-tauri`; UI: the touched component tests and `npm run build`. Docs-only changes: none.

## 11. Risks

| Risk | Effect | Mitigation |
|---|---|---|
| A Steam client update stops drawing on Sikarugir (REQ-STEAM-22) | black window, no sign-in | `noWindow` is reported only as "Steam's UI did not start in time" (Q-19: a black window cannot be detected); a newer engine is an ADR-level change later |
| Login, library page, download or `-applaunch` do not work (not shown yet) | the feature stops at slice 1 | G-1 before the build (D-Q08) |
| The probe cannot see `WINEPREFIX` or the Windows program in process data | Ready and follow fail | fallback by a Unix-form program under the prefix (4.2; the wineserver fallback is withdrawn); if neither rule can be read, stop and report; decided at G-1 before slice 3 |
| `ActiveUser` not set under Wine | "signed in" unknown | the weaker fallback of 4.2; G-1 |
| Valve replaces `SteamSetup.exe` | setup refused until the pin list is updated | ADR-009: a plain message; the project refreshes the pin; revisit with an Authenticode check if it happens often. Note (revision 2026-12-22, test plan D7): the pin dates from 2026-12-21; the Domain expert checks during G-1, on the G-1 machine, that the file Valve serves still has a pinned SHA-256 (the hash only, compared, nothing run outside G-1's own plan); a new value is added to the list by the Engineer with the date and source, and ADR-009's pin table is updated by the TA. The TA did not download anything for this note |
| Steam writes an account name to its standard output | a name in `steam.log` | `WINEDEBUG=-all`; checked at G-1; if seen, the Steam process output is discarded after its first 15 s |
| Games that use a publisher launcher outside their install folder | the game is not followed; the launch ends early | out of scope (other store clients are a not-goal); reported as a quick exit if it happens |
| Two Wine Steam clients (Porting Kit, CrossOver) running at once | none for us: the probe matches only our `WINEPREFIX` | |
| Quit waits up to 35 s | the app's process lingers after the window closes | the window is hidden at once; measured at R-4 |
| A game's saves inside the prefix are deleted with Steam | data loss the person did not expect | the confirmation says it (Designer) |
| `service.rs` grows further | review cost (SAD section 10) | Steam use cases go in a new `service/steam.rs` submodule of `App` if the Engineer prefers (opinion) |

## 12. Slices (each one mergeable after the Tester's PASS)

| Slice | Contents | Requirements | Depends on |
|---|---|---|---|
| **1. Setup + Open Steam (the D-Q02 checkpoint)** | `core::steam` (types, plan, space, issues, limits), `SteamHost` port, adapter `setup`, `command`, `probe` (processes only), `client` (start, open, shutdown), `remove`; commands `steam_status`, `setup_steam`, `cancel_steam_setup`, `open_steam`, `steam_space`, `remove_steam`; events `steam-setup-progress`, `steam-state`; the quit hook; storage item; the Designer's entry point, setup card, Remove confirmation; `state.json` | REQ-STEAM-01..11, -14, -22..26 (except the parts about games) | G-1 items 1-2; ADR-008, ADR-009 (accepted 2026-12-21) |
| 2. Steam games in the library | `manifest.rs`, `steam_hidden.json`, `games()`/`games_stamp()`, `GameView.source/steam`, `steam-games-changed`, `steam_uninstall_game` (D-Q04) | REQ-STEAM-12, -13 | slice 1; **[DE Q-21]**; ADR-010 (accepted 2026-12-21) |
| 3. Play | `play_steam_game`, Ready wait (`reg query`), the sign-in watch after setup (4.4, revision 2026-12-22), `-applaunch`, `SteamGameProcess`, `ran_for()`, Stop, lock, play time, quick-exit wording | REQ-STEAM-15..20 | slice 2; G-1 items 3-4 and the probe facts; **[DE Q-23, Q-27]** |
| 4. Docs and finish | PC-INSTALL.md, user guide Steam section, TROUBLESHOOTING.md, SAD/INTERFACE-SPEC/DATA-DICTIONARY/SECURITY-PRIVACY as built | REQ-STEAM-27, the SAD host listing of REQ-STEAM-02 | slices 1-3 (docs need no tests) |

Slice 1 is useful alone: the person sets Steam up, signs in, installs and plays from Steam's window, and vuretro closes it on quit (D-Q02 option B as a checkpoint). REQ-STEAM-21 (per-game renderer) is S2 (section 8).

## 13. ADRs

- **ADR-008** (Accepted 2026-12-21): one shared Steam setup in `<data>/native/steam/` with a versioned `state.json`, the Sikarugir engine only, and a probe-based supervisor whose lifecycle follows D-Q05.
- **ADR-009** (Accepted 2026-12-21): Valve's installer fetched from `cdn.cloudflare.steamstatic.com` and verified against a pinned SHA-256 list (new external host).
- **ADR-010** (Accepted 2026-12-21): Steam games in the library keyed `steam:<appid>`, new Steam commands and events, `play_steam_game` with `-applaunch`, and following the game by its install folder; additive `GameProcess::ran_for`.

The SAD (sections 2, 4, 5, 6, 9), INTERFACE-SPEC (2.2, 2.4, 4.1, 6.2), DATA-DICTIONARY and SECURITY-PRIVACY (section 5, section 8) were updated by the TA on acceptance (2026-12-21, marked "accepted, not built") and are updated again as built (slice 4): the SAD and the ADR status lines on 2026-12-23 (DOCREF-SAD-1); the ADR index, INTERFACE-SPEC, DATA-DICTIONARY and SECURITY-PRIVACY are still owed (DOCREF-SAD-1 report, DOCREF-IFDD-1).

## 14. Dependencies on the Domain expert and on G-1

The Domain expert answered Q-19..Q-27 on 2026-12-21 (`2026-12-21-steam-answers-g1-plan.md`); most answers are documentation that G-1 confirms.

| Point in this design | Answer used | Still waits for |
|---|---|---|
| Winetricks steps; overlay | Q-22: none; overlay left on by default; `gameoverlayrenderer64` named if ever disabled | G-1 B2 (crash or black frames would add the override) |
| Free space | Q-24: 4 GB, plus 1 GB without the engine | growth after sign-in (G-1 B0) |
| Manifest fields, `StateFlags`, hidden IDs | Q-21: bits and denylist as in 5.1 | real manifests at G-1 B0 |
| `-silent`, time to Ready, `-applaunch` while starting | Q-23: tray start with a saved login; 90 s + 120 s | G-1 B3, B4 |
| SteamStub games | Q-27: start through `-applaunch` in most cases | G-1 B1 says whether the G-1 game has `.bind` |
| Black window | Q-19: not detectable; prevented by the fixed engine; `console_log` "painted" is not a signal | none: `noWindow` means "UI process not up in time" |
| Same prefix and wineserver | Q-20: still a hypothesis, supported by the registry key | G-1 B2 (satisfied by design for Steam-installed games) |
| Anti-cheat | Q-25: file markers; Sikarugir rewrites the EAC launchers of ELDEN RING and ARMORED CORE VI so they start offline (RULE-WINE-34) | not in slices 1-3; a stakeholder note (below) |
| Rule numbering | Q-26: proposal adopted in this document's citations | the DE creates `spec/domain-wine.md`; the BA updates the spec's IDs |
| Login, library page, a download, `-applaunch` play | | G-1 items 1-4 |
| Installer pin (ADR-009) | | the file Valve serves still matches a pinned SHA-256 (test plan D7, revision 2026-12-22); Domain expert at G-1 |
| Probe facts | | **added to G-1 B2 by request (through the PM):** for `steam.exe` and the game's process, record whether `ps -E -o command` (own user) shows `WINEPREFIX=<test prefix>` in the environment and the Windows or Unix program path in the command line; and grep the Wine output of the Steam process for the account name after sign-in (only "found / not found" is reported) |

For the stakeholder (information, not a decision now): the Sikarugir engine itself starts ELDEN RING and ARMORED CORE VI without their anti-cheat (offline mode, RULE-WINE-34). That is the engine's behaviour, not something vuretro adds. Whether to show a note before Play on games with anti-cheat markers (Q-25) is a later Designer and stakeholder item.

## Not verified

- Nothing was built or run for this design; no web page was read. All Steam behaviour not marked "DE confirmed (machine)" is doc/knowledge or opinion: `-silent`, `-applaunch`, `-shutdown`, `steam://uninstall`, the second-`steam.exe` hand-off, the `ActiveProcess\ActiveUser` value, the manifest format and `StateFlags`, Steam's cached art layout.
- That `sysinfo` 0.33 returns the environment and full command line of Wine processes on macOS is from my knowledge of the crate, not checked in its source or run.
- The Domain expert's answers to Q-19..Q-27 were read after the first draft and folded in; most of them are documentation that G-1 has not yet confirmed.
- Only one Mac (M5 Pro, macOS 26) has ever run Steam on Sikarugir (E1, 2 runs, login form only).
- The performance numbers are budgets, not measurements.
- Revision 2026-12-22: the Stop bounds (D1) assume a download that keeps delivering data; a stalled read ends only at the HTTP agent's receive timeout, which was not measured. Whether the Sikarugir archive unpacker lets the flag be checked between entries was not read in its code. The slice-1 code in the Engineer's worktree was read only to check when `state.json` is first written and how the guard matches today; nothing was run.
- Whether Wine's `reg query` and `winecfg /v` behave the same on Sikarugir as on upstream Wine is assumed (E1 used `winecfg /v win10` successfully; `reg query` was not run).
