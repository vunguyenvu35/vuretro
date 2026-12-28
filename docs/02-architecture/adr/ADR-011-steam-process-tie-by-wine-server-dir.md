---
id: ADR-011
status: accepted
date: 2026-12-23
author-role: ta
sources: >
  docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md (section 3, B2/B4; RULE-WINE-37..43);
  ADR-008 (probe P1, line "Done on acceptance": fallbacks of tech-design 4.2); ADR-010 (F1, F2; "Conditions for revisiting");
  docs/03-design/STEAM-1/tech-design.md 4.2, 6.3, 9, 11; TA-REVIEW-STEAM-1-S3 (M3 and r2 re-check);
  slice 3 code read at 64c26a2 (adapters/steam_play/matching.rs, real.rs); slice 1 at 1575244 (adapters/steam/probe.rs);
  Cargo.lock (libc 0.2.191 already in the tree); Wine's server directory naming (doc/knowledge, confirmed by the DE's stat numbers);
  build state checked on main at 82836a3 on 2026-12-23 (git log, the files named in the Status line; DOCREF-SAD-1), decision text unchanged
links: STEAM-1; ADR-008; ADR-010; tech-design STEAM-1 "Revision 2026-12-22 (G-1 B2)"
---
Role: ta

# ADR-011: A process belongs to the Steam prefix when it holds the prefix's Wine server directory open; it is then classified by its Windows program path
- Status: Accepted (2026-12-22); built: slice 3 merged 35150c3 (2026-12-23; now `crates/library/src/adapters/wine_procs/matching.rs` and `tie_macos.rs`, moved from `adapters/steam/` by PC-HANDOFF-1, 6283a17, with no change of the decision; `libc` as a macOS-only dependency), with the in-force revision 2026-12-23 of the tech design (resumable region walk, the spawned `steam.exe`)
- Date: 2026-12-22   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-22, in his own words "theo khuyến nghị, chọn T1 và merge phần 1 trước" (relayed by the PM): T1 accepted; slice 1 merges first with the known gap below   Links: amends ADR-008 (probe P1, the "running" half) and ADR-010 (F1, which processes count as "of the Steam prefix")

## Context (problem, forces, constraints)
ADR-008 P1 and ADR-010 F1 find Steam's processes and the game's by `WINEPREFIX=<steam prefix>` in each process's environment. The fallback in tech-design 4.2 used a Unix-form program path under the prefix. G-1 (2026-12-22, Sikarugir 10.0, confirmed (run)) shows that **neither can be read**:
- `ps -E` and `sysinfo` show no environment for any Wine process. Only `wineserver`, a native program, shows `WINEPREFIX`.
  - *Correction (DE, ADR-011 tie check, 2026-12-22):* the raw kernel data (`KERN_PROCARGS2`) of every Wine process of the prefix **does** hold `WINEPREFIX=<prefix>`. Only `ps -E` fails to show it. Whether `sysinfo`'s `environ()` returns it is unverified. The decision below does not depend on this (see "Conditions for revisiting").
- Command lines are Windows form only (`C:\Program Files (x86)\Steam\steam.exe`).
- Every Wine process has parent PID 1.

The conditions for revisiting both ADRs are met: ADR-008 "the probe cannot see Steam", and ADR-010 "Wine processes do not expose the prefix".

A Windows path alone cannot be used: it is the same in every Wine prefix (Porting Kit, CrossOver), and Stop would then signal another app's game (TA-REVIEW-STEAM-1-S3 M3).

Positive signal found at G-1: every Wine process of a prefix holds files open in `/tmp/.wine-<uid>/server-<hex st_dev>-<hex st_ino>/`. The two numbers are the device and inode of the prefix folder, and G-1 checked them against `stat`. This is how Wine names the one server of a prefix, so two prefixes cannot share it.

Other confirmed facts:
- The process's `cwd` is a Unix path inside the prefix.
- `RunningAppID` in the registry is the app ID while the game runs and 0 after.
- The first launch runs `Steam\bin\SteamService.exe /installscript <game folder>\...vdf` before the game.
- The program's case can differ from the file on disk.

This affects slice 3 (following the game, Stop) **and slice 1** (the supervisor's state). Slice 1's probe matches `wineserver` by its environment, but never `steam.exe` or `steamwebhelper.exe`. A running Steam would show as `stopped`. The quit hook still works, because `wineserver` counts as "a process of the prefix".

Constraints:
- No credential file may be read (SECURITY-PRIVACY 7).
- Probe cost: ≤ 20 ms per probe, ≤ 1 % of one core while a game runs (TD 9).
- No new process spawned per probe while a game plays.
- Users configure nothing.

## Options (each: pros, cons, cost)

| Option | Pros | Cons | Cost |
|---|---|---|---|
| **T1. Server-directory tie.** For each process whose first argument is a Windows-form path (only Wine processes), list its open descriptors with `proc_pidinfo(PROC_PIDLISTFDS)` and `proc_pidfdinfo`. It is ours when a descriptor's path, either a file (vnode path) or a Unix socket (local or peer address), lies under the components `.wine-<uid>` / `server-<dev hex>-<ino hex>` of **our** prefix (`stat` of the prefix, once per probe). Cache the verdict per (PID, start time). Then classify by the program path only (recommended) | Strong and inherent to Wine: a process cannot talk to its prefix without the server, and another prefix has another inode, so another app's Steam or game can never match. Reads descriptor paths only, never file contents and never environments, so it is more private than today's environment read. No process spawned. Survives a vuretro crash (adoption still works). Steady cost is small because only new PIDs are scanned | `unsafe` FFI to `libc` on macOS, in one small module. `libc` becomes a **direct** dependency (it is already in `Cargo.lock`, MIT/Apache-2.0, no new code in the tree). Depends on Wine's server-directory naming (stable in Wine for many years, doc/knowledge; confirmed on Sikarugir 10.0 only). Which descriptor type carries the path (socket or file) must be checked once on the G-1 prefix. Cost not measured | about one day of adapter code and tests; no IPC, stored-format or UI change |
| T2. `cwd` tie. A process is ours when its current folder (sysinfo `cwd`, already a dependency) is inside the prefix | No `unsafe` and no new dependency; the cheapest (one call per process) | Weaker. `cwd` is the Windows current folder, which a program may change at any time. A game that moves it to a drive that leads out of the prefix loses the tie: it looks ended (a false quick exit), and Stop misses it. Wine's syncing of the Unix `cwd` was seen for two programs only | half a day |
| T3. Steam's `RunningAppID` (ADR-010 F2) for "the game is running", plus the Windows path for the PIDs | Steam's own view; confirmed at G-1 | Needs `wine reg query` every 2 s, a Wine process each time (about 0.3-1.5 s), which breaks the in-game budget. The alternative, reading `user.reg`, lags and also holds `AutoLoginUser` (the account name, RULE-WINE-44), so it may not be opened. Stop still needs PIDs, and the Windows path alone matches other prefixes (M3) | rejected |
| T4. T1 or T2 (either signal ties a process) | covers a process whose descriptor scan fails | Two rules to test, and T2's false negatives are still possible for the descriptor-less case, which has not been seen | T1 + half a day |
| T5. Stop and drop Play (STEAM-1 ends at slice 2) | no risk | REQ-STEAM-15..20 are not met; Play only from Steam's window | none |

Rule common to T1, T2 and T4, from G-1 RULE-WINE-40/41: classify by the **program path** only, never the whole command line, so `SteamService.exe /installscript ...\common\<game>\...` is not the game. Compare without regard to case. Tell `steam.exe` and `steamwebhelper.exe` by name before the game-folder test.

## Decision (one sentence)
Accepted (2026-12-22): **T1**. A process belongs to the Steam prefix only when it holds our prefix's Wine server directory open, read through `libc` `proc_pidinfo` on macOS. It is then classified by its Windows program path, case-insensitively. Slice 1's supervisor probe and slice 3's follow and Stop use the same rule, and the process environment is no longer read.

## Consequences (good, bad, follow-up work, remaining risks)
- Merge order (the same decision): slice 1 is merged first with its environment-based probe and a **known gap**: on Sikarugir 10.0 a running Steam shows as `stopped`, because `steam.exe` is never matched; the quit hook still closes Steam, because `wineserver` matches. T1 replaces slice 1's probe at the slice 3 merge, and there is no release between them (CD-032/CD-033).
- Built in slice 3 r4 (2026-12-22, code `84be693`), two adapter choices accepted by the TA (TA-REVIEW-STEAM-1-S3, r4 re-check): (1) only **vnode** descriptor paths are read, not Unix sockets, because Sikarugir's sockets carry no path and the server directory shows as `tmpmap-*` files; (2) a "not ours" verdict is cached only for a process older than 5 s (a fresh Wine process may not hold its server files yet), "ours" at once. If a real Wine process turns out to hold the `tmpmap-*` files only as mappings (no descriptor), the reader also lists mapped regions (`PROC_PIDREGIONPATHINFO`): an adapter change inside this decision, not a new ADR.
- Ruled after the real tie check (TA, 2026-12-22): **mapped regions are part of the tie**. When the descriptor pass finds nothing, a bounded pass over the process's file-backed memory regions (`proc_pidinfo(PROC_PIDREGIONPATHINFO…)`) looks for the same two path components. A process that only maps its server files, as the storage service does, is then tied, and the tie no longer depends on a game keeping an fd open. Bound: at most 4096 region calls or 10 ms per process, stopping at the first hit; past the bound it counts as not ours. It runs once per new PID because of the cache. This is inside this decision ("holds the server directory open" covers a mapping); no new ADR.
- Ruled 2026-12-23, after the first real Play (tech design "Revision 2026-12-23"), inside this decision:
  - A region walk that runs out of budget is never cached as "not ours". It resumes from a cursor under one shared walk budget per probe (6 ms), and the processes that matter (`steam.exe`, the game) are walked first.
  - The `steam.exe` that the app itself spawned through the one builder is "ours" by construction while that PID and start time live. That is positive evidence, consistent with this decision's rule; hand-off processes never count.
- Done on acceptance (TA, 2026-12-22): ADR-008 and ADR-010 carry "superseded in part by ADR-011"; SAD 5.4; SECURITY-PRIVACY 7; tech-design "Revision 2026-12-22 (G-1 B2)" marked in force; ADR index row.
- Good:
  - Another prefix's processes can never be matched, so Stop can never signal another app's game.
  - It works with what Sikarugir shows.
  - Slice 1's state becomes right: `starting`, `signedOut` and `ready` are seen.
  - No environment of any process is read any more: a privacy gain over P1.
  - ADR-008's lifecycle, ADR-010's K1/F1-follow/I1, and every IPC and stored format are unchanged.
- Bad:
  - The first `unsafe` FFI in `vuretro-library`.
  - macOS-only code, which is fine because Steam is macOS-only (REQ-STEAM-01).
  - It relies on Wine's server-directory naming; a future engine that moves it (for example away from `/tmp`) breaks the tie. The match is on the two path components, not on `/tmp`, so a moved base folder still works.
- Follow-up on acceptance:
  - **TA:** ADR-008 and ADR-010 get a "Superseded in part by ADR-011" note. Update SAD 5.4, SECURITY-PRIVACY 7 (descriptor paths read, no environments) and TD 4.2/6.3 (already written, marked "on acceptance").
  - **Engineer:** the brief in tech-design "Revision 2026-12-22 (G-1 B2)", in slice 3, with the probe module reused by slice 1 at the merge.
  - **Domain expert:** record RULE-WINE-37..45.
- Remaining risks:
  - A Wine process that has not yet connected to the server in its first milliseconds; the follow debounce absorbs it.
  - Descriptor scan cost on a Mac with many Wine processes; to be measured.
  - A game started through a launcher outside its folder (unchanged from ADR-010).

## Validation (spike, test, measurement) and results if run
| Item | Result |
|---|---|
| Environment of Wine processes visible (G-1 B2) | no, for steam.exe, steamwebhelper, steamservice and the game; only `wineserver` (confirmed (run), DE) |
| Unix-form program path visible | no; Windows form only (confirmed (run), DE) |
| Server directory `server-<dev>-<ino>` open in every Wine process of the prefix; numbers equal `stat` of the prefix | yes, `server-1000011-26fec6b` = 16777233 / 40889451 (confirmed (run), DE, via `lsof`) |
| Descriptor type that carries the path (vnode or Unix socket) | regular files `.wine-501/server-1000011-26fec6b/tmpmap-*` (type REG, 10+ each) for `steam.exe` and a `steamwebhelper.exe`; their Unix sockets carry no path (`->0x...`) (`lsof -p`, read only, Engineer, 2026-12-22). The game was not read (it had ended); that it holds `tmpmap-*` too is G-1's statement. Whether lsof listed them with a numeric FD (an open descriptor) or as a mapping (`txt`/`mem`) was not recorded |
| FFI reader on a real process | `descriptor_paths` read this test process's own descriptors and found a held file under a `.wine-501/server-...` folder (macOS, normal test). **Not yet run against a running Wine process** (`real_tie_on_the_g1_prefix` found no Wine program running) |
| Real tie on a running Steam and game (`real_tie_on_the_g1_prefix`, DE, 2026-12-22) | ok. 16 Wine programs, 8 tied by open descriptors: `steam.exe`, 4 `steamwebhelper.exe`, the game (18 open `tmpmap-*` fds), `steamservice.exe` and the overlay helper. Not tied: Wine's 7 services, and the webhelper storage service, which only **maps** the server files (`txt`) and has no open fd. Cold scan 2.98 ms, warm 79 µs. Game classification with the real folder was not tested (the folder was passed as `None`) |
| Command-line shape (`KERN_PROCARGS2`) | `argv[0]` = the unquoted Windows path, spaces kept, one string; `argv[1]` = `""` (steam.exe, the game); the webhelper has one switch per argument |
| Cost of one probe against the 20 ms budget | 15.3-16.3 ms for 675 processes, debug build, x86_64 toolchain, no Wine running (Engineer, ignored test `real_probe_timing`); almost all of it the `sysinfo` refresh. With Steam idle in game: about 0.8 % of one core at one probe per 2 s, inside the 1 % budget but close |

Conclusion: the environment-based probe cannot work on Sikarugir 10.0, and the server-directory tie is the only positive per-process signal seen.

Remaining work:
- the descriptor type (one `lsof` read on the G-1 prefix, by the Engineer or the DE);
- an ignored timing test, plus one `steam.log` probe-duration line on a real Mac at R-3;
- tests with fake descriptor lists.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
- Wine's server-directory naming rule (`/tmp/.wine-<uid>/server-<dev>-<ino>`) is from my knowledge of Wine's source, not re-read; G-1 confirmed it on one prefix and one engine.
- I have not run `proc_pidinfo` against a Wine process. That a same-user process may list another same-user process's descriptors without special rights is doc/knowledge; `lsof` did it unprivileged at G-1.
- That Wine keeps the Unix `cwd` in step with the Windows current folder (T2) was seen for two programs only.
- One Mac, one engine, one game (Spacewar).

## Conditions for revisiting
- `WINEPREFIX` is in the kernel's process data (DE correction, 2026-12-22). It is **not** brought back while T1 works: T1 reads no environment, and an environment holds other apps' secrets. Revisit (a decision for the stakeholder) only if `sysinfo` is shown to return it **and** T1 with regions misses a game or costs over budget on a real Mac; even then, only the one `WINEPREFIX=` entry would be kept, as slice 1 does.
- Wine moves or renames its server directory.
- The descriptor scan costs more than the 20 ms budget on a real Mac (then T4 with `cwd` as a cheap first test).
- A sandbox or entitlement change in macOS that stops same-user descriptor listing.
