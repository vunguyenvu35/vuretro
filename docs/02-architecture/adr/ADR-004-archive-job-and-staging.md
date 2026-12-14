---
id: ADR-004
status: accepted
date: 2026-12-14
author-role: ta
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 3.2 to 3.4, 6); docs/01-business-analysis/spec/wiz-archive.md (revision 3, section 5); src-tauri/src/commands/{pc,cores,update}.rs (existing event pattern); sysinfo-0.33.1 source in the local registry
links: docs/03-design/WIZ-ARCHIVE/tech-design.md, docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: ta

# ADR-004: Archives in the PC wizard run as a staged job: a long command with progress events, a question answered by returning, a staging folder with a marker and a lock, and the sysinfo `disk` feature
- Status: Accepted (2026-12-14)
- Date: 2026-12-14   Proposed by (role): ta   Decided by: the user, 2026-12-14, in his own words "theo khuyến nghị, chấp nhận hết" (relayed by the PM), accepting this ADR as recommended (A1, B1, C1, D1, E), the rar cancel limit (bounded by the largest single entry, honest message, no custom FFI), and REQ-WIZA-58 runtimes for both the archive case (b) and the existing picked-folder branch   Links: docs/03-design/WIZ-ARCHIVE/tech-design.md

Evidence labels: **read** (source read in this session), **opinion** (my judgement). Nothing was built or run.

## Context (problem, forces, constraints)
WIZ-ARCHIVE lets the wizard take a `.zip`, `.7z` or `.rar` of up to tens of GB. That needs (1) a command that runs for minutes, reports progress and can be cancelled, and that sometimes has to ask the person one question; (2) a place for half-unpacked files that is cleaned if the app dies; (3) the free space of a volume; (4) a stop signal and progress on `unpack::extract`. The repo's rule: a change to a contract between modules (API, stored format, IPC) needs an ADR. Today the wizard's `inspect` is a short synchronous command and install is a long command with text log events (`pc-install-log`). Other long commands already emit events (`core-progress`, `update-progress {done,total}`, `covers-updated`; read). Constraints: no manual setup for the user; Windows, macOS and Ubuntu must build; the core crate does no I/O; untrusted archives.

## Options (each: pros, cons, cost)

### A. How a long command asks its one question
| Option | Pros | Cons | Cost |
|---|---|---|---|
| A1. Return an outcome that says "ask", keep the staging, answer with a second short command (recommended) | No thread waits for the page; nothing to time out; closing the window at the question is like any idle moment; each call is testable as a pure function | The job's state lives on disk between the calls (the staging folder) and in one job slot in memory | three short commands plus one slot |
| A2. One long command that emits a question event and blocks on a channel until an answer command arrives | One call from the page's view | A page that never answers leaves a blocked thread and an open job; reload or crash leaks it; harder to test | a channel registry and timeouts |
| A3. Make the existing `inspect_pc_installer` long | No new command | It would block the Requirements step for minutes with no way to ask or cancel | not workable |

### B. Progress delivery
| Option | Pros | Cons |
|---|---|---|
| B1. Tauri event `pc-archive-progress {job, phase, files_done, files_total, bytes_done, bytes_total}`, at most 4 per second (recommended) | Same pattern as every other progress in the app; no polling loop | One new event kind (additive) |
| B2. Polling a status command | No event | A job table and a timer for no gain |
| B3. Reuse `pc-install-log` text lines | No new event | Numbers must be parsed from text; fragile |

### C. Where half-unpacked files live and how a crash is cleaned
| Option | Pros | Cons |
|---|---|---|
| C1. `<data>/native/pc/.arc-<job>/{marker.json, content/}`, a lock file `.staging.lock` held with `File::try_lock` for the process lifetime, a start-up sweep that removes only direct children of that folder matching the strict name and marker rule, `.del-*` for instant cancel (recommended) | Same volume as the games (rename, not copy); the OS releases the lock if the process dies, so "no longer running" is exact and safe with two app instances; never deletes outside the folder | Two new temporary files (marker v1, lock); a second instance cannot stage |
| C2. A pid in the marker and a process lookup | No lock | pids are reused; a second instance can delete live staging |
| C3. Staging in the OS temp folder | Standard place | Often a different volume: the move becomes a 17 GB copy; the OS temp can be small |

### D. Free space
| Option | Pros | Cons |
|---|---|---|
| D1. Enable the `disk` feature of `sysinfo` 0.33 already used by `library` (recommended): verified in the local registry source that the feature exists, adds no dependency on Unix, and offers `Disks`, `available_space()`, `mount_point()` | No new crate, no `unsafe`, one code path on three systems | Lists all mounts (a stuck network mount may slow it; opinion); the mount is chosen by longest prefix; behind a `FreeSpace` trait so it can be replaced |
| D2. `libc::statvfs` on Unix and `GetDiskFreeSpaceExW` on Windows | Exact, one syscall | Direct `libc` and `windows-sys` dependencies, `unsafe`, two code paths |
| D3. `fs4`/`fs2` | Small | Not in the local registry (not verified); new crate |

### E. Extraction API
`unpack::extract_with(archive, dest, &Control) -> Result<Extracted, ExtractError>` with a cancel flag, a progress callback, a declared-total limit; `extract(archive, dest)` stays as a wrapper so the library import is unchanged. rar can be stopped between entries only (the crate exposes no callback; read), which is a known limit of REQ-WIZA-41. Pure `copy_limited` over `Read`/`Write` carries the checks so tests need no disk.

## Decision (one sentence)
Use A1, B1, C1, D1 and E: an archive is prepared by a staged job (list command, long unpack command with the `pc-archive-progress` event, a question answered by the returned outcome and a second short command), unpacked into a marked staging folder protected by a process-lifetime lock and swept at the next start, with the free space read through `sysinfo`'s `disk` feature behind a trait.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the long work is cancellable and leaves no files behind in every case the app can control; nothing is written to the library until the person presses Install; every rule is a pure function or has a seam, so most of it runs in CI.
- New IPC surface (additive, no existing command changes): `inspect_pc_archive`, `unpack_pc_archive`, `resolve_pc_archive`, `discard_pc_archive`, `cancel_pc_archive`, `install_pc_archive`, `pc_archive_status`, the event `pc-archive-progress`, `pc_options.archive_formats`, a structured error `ArchiveIssue {kind, ...}` for the new commands (existing commands keep string errors). New temporary on-disk artefacts: `marker.json` v1 and `.staging.lock`. No stored format (`PcProfile`, `.pcgame`) changes.
- Bad: one more long-running pattern to maintain; a second app instance cannot stage; the rar stop limit; 7z and rar memory is chosen by the archive and not bounded by us.
- Note (2026-12-14, after step 3a): when the destination is on another volume, staging sits beside it and a pointer file `.arc-<job>.ptr` in the pc folder lets the start-up sweep find it (tech-design 11b R1). Same marker v1; no format change.
- Follow-up: SAD section on the staged job after acceptance; a backlog row for the leftover `<id>` folder of a crashed install (existing gap); LIC-UNRAR stays a separate item; the single switch for rar is the Cargo feature `rar` (see the design, 3.8).
- Remaining risks: `File::try_lock` and `remove_dir_all` semantics are from my knowledge of the std release notes, not re-read; `sysinfo` on APFS firmlinks and network mounts not run.

## Validation (spike, test, measurement) and results if run
Not run. The Engineer's step 0 (E0c in the design) checks `File::try_lock` on three platforms (compile), the `Disks` call time and the chosen mount on the dev Mac, the 7z/rar link behaviour. Hand checks on a real Mac with the 17.4 GB archive: memory, peak disk, cancel at half, kill and restart sweep.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Everything here is from reading source and documents; no program was built or started. The facts about sysinfo are read from `sysinfo-0.33.1` in the local registry; those about the std library, zstd windows and Wine/APFS behaviour are from knowledge and not verified here. Manual checks still needed: the real archive on a real Mac, a kill-and-restart sweep, a near-full disk.

## Conditions for revisiting
A second long job type appears (then generalise the job slot); a real archive needs rar entries to be stopped inside a file (then call `RARSetCallback` through `unrar_sys`); `sysinfo` disk listing is slow or wrong on a supported OS (then D2 behind the same trait); the app gets a single-instance plugin (then the lock may be simplified); the stakeholder wants resume of a half-unpacked archive (Q-06 B).
