---
id: ADR-INDEX
status: approved
date: 2026-12-21
author-role: ta
sources: ADR-001, ADR-002; handbook v1.0 section 6.3
links: docs/06-governance/process.md
---
# Architecture decisions

| ADR | Decision | Proposal | Main reason | Conditions for changing our mind | Status |
|---|---|---|---|---|---|
| [001](ADR-001-date-added-field.md) | Store the date a game was added | option B (the user chose it) | Home can mark "New" and list "Recently added" | see the ADR, "Conditions for revisiting" | Accepted |
| [002](ADR-002-native-games-on-home.md) | Show native games on Home and give the UI their play time | option C (the user chose it) | Home goal: see what you played last and start it | see the ADR, "Conditions for revisiting" | Accepted |
| [003](ADR-003-torrent-engine.md) | Torrent engine for TOR-39: librqbit with `disable-upload` behind a port; zip and 7z readers kept with our own limit-counting loop; rar stays handed over as is | librqbit option A | Pure Rust, Apache-2.0, can refuse to send piece data by itself, lazy session means nothing runs while the feature is off | Upload counter not 0 in the local swarm test; engine unmaintained; build fails on a platform; user wants rar unpacked | Proposed |
| [004](ADR-004-archive-job-and-staging.md) | Archives in the PC wizard: staged job (long command with progress event, question answered by returning an outcome), marked staging folder with a process-lifetime lock and start-up sweep, `extract` with a stop signal and progress, sysinfo `disk` feature for free space | options A1, B1, C1, D1, E | Cancellable, leaves no files behind, nothing written to the library before Install, same pattern as the app's other progress events, no new crate | A second long job type; a rar entry that must be stopped inside a file; sysinfo disk call slow or wrong; single-instance plugin added; resume wanted (Q-06 B) | Accepted (2026-12-14) |
| [005](ADR-005-base-failure-record-and-log.md) | BASE-RETRY: a failed base verb is a per-verb mark `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>` in `ready`, a per-game log `winetricks.out` (256 KiB cap), a `retry_pc_base` command and a status query, `W_CACHE` in an app folder | option A | A verb is judged alone, old files and apps keep working, the retry can clear one verb | more mark kinds with fields (then a versioned file); the log needed in the UI | Accepted (2026-12-15) |
| [006](ADR-006-cabextract-provisioning.md) | BASE-CABEXTRACT: a pinned, checksum-verified universal macOS cabextract built and published by the project, fetched into `native/wine/tools/bin`, first on PATH for winetricks only | option A | Only a project-built binary covers both Macs with a stable URL (Homebrew: arm64 only; conda-forge: Intel only) | signed upstream binaries; another source covering both CPUs; a licence finding | Accepted in full (2026-12-15; licence reading, source-offer wording and README note decided, CD-024 section 9); binary built and published as release `tools-cabextract-1.12`; code merged (fb41290, Tester PASS r2), not yet tried on a real Mac |
| [007](ADR-007-game-exited-quick-exit.md) | PC-QUICKEXIT-1: `game-exited` carries `{ quickExit: null \| {game, runSecs, cause, files, log, logShown} }`; `ports::Exit` gets `code: Option<i32>`; `App::watch` returns the result | option A | One event the page already handles, once-only and lock rules unchanged, listeners that ignore the payload keep working (same pattern as ADR-005) | a second consumer of exit details; exit results to be stored; typed event bindings that make payload changes breaking | Accepted (2026-12-21; with T = 15 s and `WINEDEBUG=-all` kept); built, merged 8cb013c (Tester PASS r2); real-game check pending |

The PM (acting for the TA only for this index) filled it from the two ADR headers; the TA keeps it current from now on.
