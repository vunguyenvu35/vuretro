---
id: TD-BASE-RETRY
status: implemented (merged fb41290, Tester PASS r2; not tried on a real Mac)
date: 2026-12-15
author-role: ta
sources: docs/01-business-analysis/spec/base-runtimes-retry.md (REQ-BASE-01..11, Q-07..Q-09); docs/06-governance/decisions/CD-024.md; docs/04-wbs/backlog.md (BASE-RETRY, BASE-CABEXTRACT); crates/library/src/adapters/wine_installer.rs; crates/library/src/adapters/native_installer.rs (`run`, `search_path`); src-tauri/src/commands/launch.rs; docs/02-architecture/ARCHITECTURE.md (lines 43, 182); THIRD-PARTY-NOTICES.md section 4; the pinned winetricks 20240105 script (fetched today into a scratch folder, read only, SHA-256 matches the pin); formulae.brew.sh and api.anaconda.org metadata and the upstream cabextract site (metadata and two source tarballs, read only, nothing run)
links: docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md, docs/02-architecture/adr/ADR-006-cabextract-provisioning.md, docs/03-design/UI-LAUNCHCARD/screen-spec.md
---
Role: ta

# Tech design: a failed base-runtimes step is recorded, logged, retryable, and its cause (cabextract) is removed (BASE-RETRY and BASE-CABEXTRACT)

Labels: **read** = seen in the code or file today; **fetched** = seen in data fetched today (metadata only, nothing executed); **assumed** = my reasoning, not checked. Nothing was built or run.

## 1. Summary of decisions
| # | Decision | Needs the stakeholder? |
|---|---|---|
| D1 | One failure mark per verb, in `ready`: `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`; the success mark `winetricks:<verb>` is unchanged; no version field is added to `ready` (additive, tolerant reader) | ADR-005 (Proposed) |
| D2 | `pending_base_verbs` skips a verb that has a success mark or a failure mark of the same engine key; a failure mark of another engine key makes it pending once (the automatic try) | ADR-005 |
| D3 | Per-game log `native/pc/<game>/winetricks.out`, appended, capped at 256 KiB (whole old runs dropped first), home folder replaced by `~` | ADR-005 |
| D4 | A new bounded runner for winetricks (output to a file, not a pipe; 900 s limit per verb; `wineserver -k` of that prefix on timeout); the shared `run()` is not changed | no |
| D5 | Retry = new command `retry_pc_base(path)`: stop that prefix's wineserver, clear only that verb's cache, remove that verb's failure mark, run the preparation at once; refused while a game runs | ADR-005 (IPC) |
| D6 | The app sets `W_CACHE` itself (an app-owned folder) so the cache to clear is known and nothing is written outside the app folders | ADR-005 |
| D7 | cabextract: pinned, SHA-256-checked, one universal (arm64 + x86_64) executable fetched into `native/wine/tools/bin`, put first on PATH for winetricks only | Q-07: the source of the binary is a stakeholder decision (ADR-006 options table, section 6.2) |
| D8 | Two ADRs, not none (section 9) | yes |

## 2. Facts checked in the code (read, head of `main`)
- `pending_base_verbs` (2232) returns nothing for the mark `nobase`; else the `BASE_VERBS` (`corefonts`, `vcrun2015`) that the recipe does not list and that have no mark `winetricks:<verb>`. It compares `m.strip_prefix("winetricks:") == Some(verb)`, so a mark `winetricks-failed:...` (hyphen, not colon) can never be mistaken for a success. read.
- `apply_winetricks` (2251) has an early return when nothing is pending (so a normal launch of a done game never reaches the tool lookup or any download: no cost on the common path). The base verbs run one by one through `run()`; a failure is only logged (2301). read.
- `run()` (native_installer.rs:75) sets `PATH` to `search_path()` itself, so the PATH that `winetricks_command` builds (Wine's `bin` first) is overwritten today. A cabextract folder put first in `winetricks_command` would be lost. read. It pipes stdout and stderr, has no time limit and no `wineserver -k`, and keeps six lines. read. It is shared with the Road Rash build, so it must not be changed for this item.
- A pipe is a hazard here: `WineEnv::run_in` (1585-1665) writes to a file "not a pipe" because Wine's server keeps a pipe open (comment in the code); the same applies to winetricks, which starts wineserver. `run_bounded` (1591) already has the pattern: file, `try_wait` poll every 100 ms, `kill`, a limit of `WINE_COMMAND_LIMIT` = 600 s; `run_in` then calls `wineserver -k` with that prefix. read.
- `Ready::read` keeps every line after the third as a mark and `write` writes them back (1519-1540). A mark it does not understand is kept and ignored. read. So old files load, and an older app reading a new file ignores the new marks.
- `apply_profile` decides "ready changed" with `ready.marks.len() != before` (2070). **A defect for this design**: replacing a failure mark by another one (a second automatic or manual try that fails again) keeps the length, and the new mark would not be written. The Engineer must compare the marks themselves, not their count. read.
- `apply_winetricks` is also called from the first set-up path (1871), from `install_game` (3608) and from the profile path (1815, 1886, 3422); each must write `ready` after it. Recipe verbs (not base) fail with an error and have no failure mark (REQ-BASE-05). read.
- `remove_installed` (2927) deletes the game's whole folder `native/pc/<game>` (`remove_dir_all`), so a log in that folder goes with the game (REQ-BASE-02). read.
- The winetricks script (pinned 20240105, SHA-256 `8f28985b...` matches `WINETRICKS_SHA256`, fetched): finds cabextract with `command -v cabextract` (so PATH decides); `w_verify_cabextract_available` also runs `cabextract -q -v`; `W_CACHE` is read from the environment, and the default on a Mac with a `~/Library` folder is `~/Library/Caches/winetricks` (script lines 5348-5364). fetched. The dev Mac nevertheless has `~/.cache/winetricks/{corefonts,vcrun2015}` (read), so the real cache place differs between runs (probably `XDG_CACHE_HOME` in some environment). That is why D6 sets `W_CACHE`.
- The app needs Rosetta 2 on Apple silicon for Wine (check at 1128-1133), so an x86_64 binary would run there too. read.
- A `FAKE_WINETRICKS` thread-local seam and a fake shell script tool exist for tests (5983-5993, 6265). read.
- The app version is available as `env!("CARGO_PKG_VERSION")` (used in `service.rs`). read.

## 3. The failure record in `ready` (D1, D2)
### 3.1 Format
```
winetricks:<verb>                                            (success; unchanged)
winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>  (new; one line per failed verb)
```
- `<verb>` is one of `BASE_VERBS` (letters, digits, `-`, `_`); `<cause>` is one of `tool-download`, `tool-refused`, `verb`, `timeout`; `<engine-key>` is 12 hex characters; `<app-version>` is the crate version (no colon).
- Causes: `tool-download` = cabextract could not be fetched (no connection or a bad answer); `tool-refused` = its checksum or size was wrong (the file was deleted); `verb` = winetricks ran and exited non-zero; `timeout` = it ran over its limit and was ended. REQ-BASE-08 needs the first three told apart.
- Why one mark per verb and not one `base-tried`: the spec needs one verb's success to be kept apart from the other's failure (REQ-BASE-01), a retry clears one verb (REQ-BASE-03), and the cause differs per verb. A single `base-tried` could say neither. Success keeps its old mark, so every existing test of the success path stays valid.
- Engine key: the first 12 hex characters of SHA-256 over `<wine binary path>\n<its modification time in seconds>` (no engine id: the path already contains the engine's own folder, see section 14, ruling 1). Not `DefaultHasher` (used by `template_dir`): its output may change with a Rust version, and a changed key means a retry, which would break "not on app update". The path is hashed, never stored. The wine path is the one `prepare_with` ends with (after the DXMT copy step), so it changes when the engine is chosen anew or fetched anew. assumed: the modification time of a pinned engine only changes when it is fetched again.
- App version: stored for the log and for support only; the code never compares it (REQ-BASE-03: no retry on an app update).
- Reading is tolerant: split on `:` into at most five parts; fewer parts or an unknown cause is read as a failure with an empty engine key, which never triggers the automatic try (so a damaged line cannot cause a retry loop); extra parts are ignored.
- No version field is added to `ready`: the file has none today, the change is additive, and both directions tolerate it (new app reads old file: no failure marks = nothing failed; old app reads a new file: ignores the mark and runs the verb again, which is the old behaviour).

### 3.2 Rule in `pending_base_verbs(recipe, marks, engine_key)`
1. `nobase` mark: nothing (unchanged).
2. Skip a verb the recipe lists itself (unchanged).
3. Skip a verb with `winetricks:<verb>`.
4. A verb with a failure mark: skip it when the mark's engine key equals the current key or is empty; otherwise it is pending (the automatic try, once per engine change, Q-01, Q-09: the cause does not matter).
5. A verb with no mark: pending (this also covers games that failed before this change, Q-05).

The function stays pure (marks in, verbs out) and takes the key as a parameter, so it is tested without Wine. When a verb is run (automatic, manual or first time) its old failure mark is removed first and the result is written: `winetricks:<verb>` or a new failure mark with the current key. That is what makes the automatic try happen once per engine change.

### 3.3 Where the result is recorded
`apply_winetricks` returns a small value (list of `{verb, cause}` for this run, plus whether the marks changed) instead of `()`, and `apply_profile` uses "marks changed" (content compare). The base verbs are still "go on without it": the function returns `Ok` after recording. Recipe verbs still return `Err`.

## 4. The per-game log (D3, D4)
- Name and place: `native/pc/<game>/winetricks.out` (the game's own folder, next to `ready`; `prefix/winetricks.log` is winetricks's own and is not used). Deleted with the game.
- Content, appended per run: a header line `=== <UTC date> <verbs> engine <engine-key> app <app-version> ===`, the full output of winetricks (stdout and stderr), a footer `=== ended: ok | failed (exit N) | timeout | not run (tool-download) | not run (tool-refused) ===`. The date is UTC ISO-8601; no new dependency (the library crate has no `chrono`; a small hand-written conversion or the epoch seconds, Engineer's choice; read: no date crate in `crates/library/Cargo.toml`).
- Size limit: 256 KiB for the file. One run keeps at most 128 KiB (its first 16 KiB and its last 112 KiB, with a line `... N bytes left out ...` in between). Before a run is appended, whole old runs (header to footer) are dropped from the top until the file fits. One bounded rule, so the log can never grow without limit and the newest failure is always there.
- What is kept out: the environment is never written; the home folder and the app's data folder are replaced by `~` and `<data>` in every line before it is written (and before it goes to the `log` callback, which reaches the page as the event `pc-preparing`). No tokens are involved in these downloads (assumed: winetricks downloads Microsoft files by fixed URLs). File mode 0600 on Unix.
- How output is captured (D4): a new function in `wine_installer.rs` (not `run()`), modelled on `run_bounded`: stdout and stderr to one temporary file in the game's folder, `try_wait` every 100 ms, new complete lines forwarded to `log` while it runs (so the banner still moves), at the end the temporary file is appended to `winetricks.out` under the caps and deleted. Limit per verb: 900 s (a constant; slower than the 600 s of a Wine command because it includes the download; assumed, to be checked with the real game: the user says "minutes"). On the limit: kill the child, then `wineserver -k` with `WINEPREFIX` set to that game's prefix only (the pattern at 1650), then record cause `timeout`. Children of the shell script that `kill` does not reach (curl, cabextract) end by themselves; there is no process-group kill because the library has no `libc` dependency (read) and adding one is not worth it here.
- The same runner is used for recipe verbs (so they are logged and bounded too, REQ-BASE-02 "every verb run"); their failure stays an error.
- The environment of the child: `PATH` = `<native/wine/tools/bin>:<Wine's bin>:<search_path()>` (the order is the whole point of D7), `WINE`, `WINEPREFIX`, `W_CACHE` (D6), and the engine's extra variables. The runner does not set PATH again (unlike `run()`).

## 5. Retry (D5, D6)
### 5.1 Command and events (IPC)
| Item | Contract |
|---|---|
| Command `retry_pc_base(path)` | Allowed when no game runs and the game is not being prepared (the service answers `PC_BUSY` as for `prepare_pc`; stopping a wineserver of a running game would kill it). Returns `Ok` when the base step ended (even if a verb failed again; that is recorded), `Err` only for a refusal or an error before anything started |
| Events during it | The same `pc-preparing` lines and `pc-prepared` as a launch (`commands/launch.rs`), so the card shows the step is run again (REQ-BASE-04) |
| Command `pc_base_status(path)` -> `{ failed: [{ verb, cause }], log: bool }` | Read-only, from `ready`; the card reads it at launch and after a retry to show the notice (Q-04). Causes are the codes of 3.1; the page maps them to words (Designer). The page never parses log lines |
| Event `pc-prepared` payload (changed from `()`) | `{ "baseStep": bool }`: `true` when this preparation ran at least one base verb or skipped one for a tool failure (a base step was attempted), else `false`. The page shows the notice only when it is `true` and `pc_base_status` lists a failure (VW-BR-30). A listener that ignores the payload keeps working. Same payload from `retry_pc_base` (always `true` when something was retried) and from `run_pc_installer`'s `pc-prepared` (`false`) |
| Signal for the automatic or manual retry (S4) | A fixed raw line on `pc-preparing`, emitted once before the first base verb of a run in which at least one verb to run has a failure mark of an earlier try (automatic) and at the start of `retry_pc_base` (manual): `Trying the Windows components again`. The UI maps it (first row, before the "winetricks", "fonts" and "runtimes" rows) to footnote S4; without it the footnote is S3. A first run (verbs with no mark, including a game that failed before this change) does not emit it |
| Constants | The library exports the two line texts (`LINE_BASE_STEP` = `Adding the Windows runtimes the game needs`, the existing line at `apply_winetricks`, and `LINE_BASE_AGAIN`); `commands/launch.rs` sets `baseStep` when it sees `LINE_BASE_STEP` or `LINE_BASE_AGAIN` or the fixed line `LINE_BASE_SKIPPED` (changed in section 14, ruling 6: it names no verb and no reason). No change to the `log: &dyn Fn(&str)` port signature |
| Port | one more method on the PC port next to `prepare_pc_game` (`crates/core/src/ports.rs`), implemented in the library adapter: `retry_pc_base(disc, log)` and `pc_base_status(disc)` |

Cause mapping, confirmed: the page reads `pc_base_status(path)` once after a setup run whose card was shown and whose `pc-prepared` has `baseStep: true`; `tool-refused` -> S8, `tool-download` -> S7, `timeout` -> S12, `verb` -> S9, an unknown or missing cause -> S9, priority `tool-refused`, `tool-download`, `timeout`, `verb` (the Designer's). `retry_pc_base` runs at once and answers `Err(PC_BUSY)` (the same constant `vuretro_core::service::PC_BUSY` as `prepare_pc`) when a game runs or this game is being prepared; in that case it emits no events (VW-BR-8b), and `pc-prepared` is not sent for a busy answer, as in `launch.rs` today.

Retry at once (not "at the next launch"): the person asked for it and sees the banner; it also avoids a state "marked for retry" in the file, so no new mark kind is needed.

### 5.2 Steps in the adapter
1. Read `ready`; collect the failed verbs; none: return `Ok` and do nothing.
2. Locate the engine of the game as `prepare_with` does; run `wineserver -k` with `WINEPREFIX` = this game's prefix (the existing pattern, no `pkill`, never by name).
3. For each failed verb only: remove `<W_CACHE>/<verb>`. The verb must be in `BASE_VERBS` (checked before the path is built, so no traversal). Other verbs' folders are not touched.
4. Remove those failure marks, write `ready`, run the normal preparation. Nothing in `game/` or the saves is touched; a verb with a success mark is never in the list.
5. The result is recorded by the same code as a first run.

### 5.3 Cache (D6)
`W_CACHE` = `native/wine/winetricks-cache` (the app's folder), set for every winetricks run of the app. Pros: the folder to clear is known; the check "nothing outside the app's folders changes" (REQ-BASE-10) holds (today the cache goes to `~/Library/Caches` or `~/.cache`, outside it); removing the app's folder removes it. Cost: a game set up before this change downloads its two verbs once more if they run again (corefonts and vcrun2015 are small; sizes not checked). When the user has their own winetricks on PATH (`find_tool` finds it first), the same variable is honoured by it (fetched: `W_CACHE` is read first). Not set: winetricks's `XDG_CONFIG_HOME` and `postinstall` folders (it writes a small config under `~/Library/Preferences`; not changed here, noted as a leak against REQ-BASE-10 to check on a clean Mac).

## 6. cabextract (D7)
### 6.1 Where it lives and how it is used
- New file `crates/library/src/adapters/cabextract.rs` (the 6000-line `wine_installer.rs` should not grow further). Same crate, same pattern as `winetricks_tool` (pin constants, `download_checked`).
- Pin table (a `const` per platform): URL (https), SHA-256, max bytes (4 MiB), version. macOS only; the one asset is a universal Mach-O executable, so the table has one entry. On Linux and Windows there is no entry: `ensure` answers `Unsupported`, and the verb is run as today (Linux winetricks uses the system cabextract; Windows has no Wine step: `prepare_with` returns at 1735, read).
- Place: `native/wine/tools/bin/cabextract` (a folder that holds only pinned tools, so that putting it on PATH does not expose Wine's other binaries first).
- `ensure_cabextract(paths, fetch, log) -> Result<(), ToolFailure>` (the seam `fetch` is the download function, so tests fake it):
  1. If `tools/bin/cabextract` exists and its SHA-256 equals the pin: done, no download (REQ-BASE-07, 09). The file is about a few hundred KB (assumed), so the check costs a few ms and runs only when a verb is pending.
  2. If it exists and differs: delete it, go on to 3.
  3. Download with a size cap; compare the SHA-256 of the whole file; on a mismatch return `Refused` and write nothing. On a transport error return `Download`.
  4. Write to a temporary name in the same folder, `chmod 755`, rename into place (a half-written file is never at the final name).
  5. If a system `cabextract` is on the search path and the fetch failed, go on without error: winetricks finds the system one later in PATH. No setting skips the check; the system tool is not downloaded by the app.
- When `ensure` fails and there is no system cabextract: the verb is not run (it would take minutes and fail), the failure mark gets cause `tool-download` or `tool-refused`, the log gets a line, and the launch goes on.
- Not installed system-wide: no Homebrew, no sudo, no change of the person's PATH or shell files; PATH is set on the child process only (REQ-BASE-10).
- Seam with BASE-RETRY: BASE-RETRY's code calls `ensure_cabextract` through a function value; until BASE-CABEXTRACT lands, a stub that answers `Unsupported` keeps BASE-RETRY complete and testable on its own (a failure is recorded and retried without cabextract).

### 6.2 Q-07: where the binary comes from (a stakeholder decision; I recommend A)
Upstream (`cabextract.org.uk`) ships source only (fetched: `cabextract-1.12.tar.gz` and `cabextract-1.11.tar.gz`; current version 1.12). Facts fetched today:
- Homebrew formula `cabextract` 1.12: bottles only for `arm64_tahoe`, `arm64_sequoia`, `arm64_golden_gate` (and Linux); no Intel macOS bottle in the list; hosted on `ghcr.io`.
- conda-forge `cabextract` 1.12: files for `osx-64` (Intel) and `linux-64` only; no `osx-arm64` file in the listing; the format is `.conda` (a zip with zstd inside).
- Source tarball SHA-256, computed today by me: 1.12 = `8f39ad5f9c076b9c62c67dea4f8649e75dcc16899a2d8122ca32ba68262cb713` (494,099 bytes); 1.11 = `b5546db1155e4c718ff3d4b278573604f30dd64c3c5bfd4657cd089b823a3ac6`. There is no signature file at the upstream address I tried (`.asc` answered 404), so the tarball hash is "what upstream served today", not a verified signature.

| Option | Source of the binary | Pros | Cons | Duty created | Cost |
|---|---|---|---|---|---|
| A (recommended) | The project builds one universal binary from the pinned upstream tarball with a short script kept in the repo, and publishes it as an asset of a release of the project's own repository, together with the source tarball and the licence text | Both CPUs in one file; stable URL we control; no third party can withdraw it; the GPL source offer is met by the same release; no archive to unpack | Someone must build on a Mac with the Command Line Tools and upload it, once per version (cabextract releases are rare: 1.11 and 1.12 are the latest two); the pin has to be bumped by hand | A build-and-publish step per version (about an hour once the script exists; first time maybe half a day); hosting on the project's release page (free); the project is the distributor under the GPL | Low, one-off; CI is off, so it is built locally |
| B | Homebrew bottle from `ghcr.io`, pinned by hash | No build | No Intel bottle today; one bottle per macOS release (a pin per OS version and CPU); an anonymous token handshake to `ghcr.io`; Homebrew may drop old bottles; the bottle may carry Homebrew-prefix paths (not checked) | Watching Homebrew's releases | Medium, fragile |
| C | conda-forge `.conda` file from `conda.anaconda.org`, pinned by hash | Stable hosting by a third party | No arm64 file for 1.12 (as listed); needs a zip and zstd reader, an archive attack surface we do not need | Same as B for arm64: none available | Not enough: does not cover Apple silicon |
| D | Build on the user's Mac with the compiler on the first launch | No hosting | Needs the Command Line Tools: a manual setup; breaks the rule "nothing by hand" | None | Rejected by the rules |
| E | x86_64-only build run under Rosetta | One slice | Same hosting as A for little saving (the lipo step is one command); Rosetta is already required for Wine on Apple silicon (read), but not guaranteed to be installed when the base step runs for a non-Wine path | Same as A | A is no dearer |

Build notes for A (assumed, not tried): `MACOSX_DEPLOYMENT_TARGET=11.0`; `clang -arch arm64 -arch x86_64` or two builds joined with `lipo`; the executable links only the system library; sign ad hoc (`codesign -s -`) after `lipo`, because an arm64 executable without a valid signature is refused by the system. A file written by the app's own download has no quarantine attribute, so Gatekeeper is not involved (assumed; the same reasoning as for the Wine builds the app already fetches). The URL host matters: I do not know whether the project's repository (and so its release assets) is public; an anonymous `ureq` download needs it to be. The PM should confirm before A is chosen.

### 6.3 Licence handling
- Process boundary: cabextract is an executable that winetricks (a shell script) starts. vuretro never links it, never includes its code in the repository (REQ-BASE-11) and does not call it itself. This is the separate-program arrangement; not legal advice, and the PM or the domain expert should confirm it.
- Which GPL: the spec says GPL-2.0-or-later. What I saw: the headers of the source files (`src/cabextract.c`, 1.11 and 1.12) say "version 2 of the License, or (at your option) any later version", the `COPYING` file in both tarballs is the text of GPL version 3, and Homebrew and conda-forge list GPL-3.0-or-later (fetched). The notice should say exactly this and not pick one; vuretro meets the stricter reading (3.0) in what it does anyway: source offered, licence text given.
- As distributor of the binary under option A, the project must give or offer the corresponding source: the same release holds the unmodified upstream tarball (pinned hash) and the build script, plus a one-line written offer in the release text and in `THIRD-PARTY-NOTICES.md`. Under B or C the third party is the distributor and the app only fetches.
- The `COPYING` text is placed beside the binary in the release; the app does not need to embed it.
- `THIRD-PARTY-NOTICES.md` section 4 (downloaded at run time) gets a row: `cabextract` | version (1.12) and the SHA-256 of the pinned binary and of the source tarball | GPL (as above) | URL of the release asset | `crates/library/src/adapters/cabextract.rs:<line>`; and the winetricks row's neighbour note "used by winetricks for cab archives". The PM adds a line to `vendor/`-style source records only if a source copy is kept in the repository (it is not, under this design; the source is in the release). The ARCHITECTURE list of pinned items (line 182) gets cabextract added when ADR-006 is accepted.

## 7. Performance budget
| Path | Budget | How measured |
|---|---|---|
| A normal launch of a game whose base step is done or failed-and-recorded | zero extra work: no tool lookup, no download, no process (the early return at 2260 stays first) | a test with a counting fake: 0 calls |
| Checking the stored cabextract | under 10 ms (one file of a few hundred KB hashed; assumed) | a unit test only asserts "no download"; the time is looked at once by hand |
| First fetch | one file under 4 MiB, one request | the size cap is a constant checked by a test |
| Log | file never over 256 KiB; the runner polls every 100 ms and forwards lines as today | test with a large fake output |
| One verb | at most 900 s, then ended | a test with a fake tool that sleeps and a shortened limit (the limit is a parameter) |
| Second launch after a failure | no base-step wait (REQ-BASE-01); the game starts as for a done game | the test of D2 plus the user's check on the real game |

## 8. Cross-platform
- macOS arm64 and x86_64: the only platforms where the base step and the pin run. One universal binary.
- Linux (Ubuntu): the base step runs with the system Wine and winetricks; no pinned cabextract; a missing system cabextract gives cause `verb` and the log says why. The Designer's wording "could not be downloaded" must not appear for it (it never gets `tool-download`). Raised to the Designer, through the PM.
- Windows: no base step (return at 1735). The new code compiles there; its tests that need a shell script are Unix only, as the existing fake-winetricks tests are (assumed they are `cfg(unix)`; to be checked by the Engineer).
- Paths: the log's `~` replacement must handle `\` on Windows only if ever reached; it is not.

## 9. ADRs: two, both Proposed (the user decides)
- **ADR-005** (failure record, log, retry command, IPC, cache place): my instructions say a change of a stored format or an IPC contract needs an ADR; the backlog row says "ADR only if the stored format is a contract". I judge the marks to be a small additive internal format with a tolerant reader, so the ADR is short and its risk is low, but it is still a stored format and a new IPC command, so I ask for the approval rather than decide it myself. It does not depend on Q-07 and can be approved now.
- **ADR-006** (cabextract provisioning): a new pinned third-party binary, a GPL licence, a hosting or build duty. It waits for the user's choice among the options of 6.2.

## 10. Test strategy
Fakes behind seams; the existing `FAKE_WINETRICKS` and a fake shell-script tool are reused (read). Behaviour tests (names are the Engineer's), all with no network and no Wine:
| REQ | Test | Real machine? |
|---|---|---|
| 01 | a fake winetricks that fails `vcrun2015`: the mark `winetricks-failed:vcrun2015:verb:<key>:<ver>` is written, `corefonts` has its success mark; a second preparation runs 0 calls for both | no |
| 01, 05 | success path unchanged: both success marks, same calls, same lines; existing tests ~6046-6060 and 6115 pass unchanged | no |
| 05 | fixtures of `ready` from before (no failure marks; marks with `nobase`; a `patched-3` file) load; a damaged failure line (too few parts, unknown cause) loads and causes no retry; an unknown extra field is ignored | no |
| 02 | log exists after success and failure with header, full output (more than 6 lines), footer; second run appends; over 256 KiB drops whole old runs and keeps the newest; home folder is shown as `~`; no environment variable text appears; the file is gone after `remove_installed` | no |
| 03 | engine key: same key on a second preparation = not retried; another engine key = pending once, then recorded with the new key, no third try; an app-version difference alone = not retried (the version field is never compared) | no |
| 03 | retry: failed marks cleared for the failed verb only; `wineserver -k` is called with that prefix only (fake server script records `WINEPREFIX`); `W_CACHE/<other verb>` still exists, `W_CACHE/<verb>` is gone; a verb name outside `BASE_VERBS` is refused; a second failure is recorded again (the content compare of 2.), log grows; refused when the service says busy | no |
| 07 | tool absent: fake fetch is called once, the file ends in `tools/bin`, executable, before the first verb; tool present with the right hash: fetch is not called | no |
| 08, 09 | wrong hash: refused, nothing at the final name, not run, mark cause `tool-refused`; fetch error: cause `tool-download`, the verb is not run, the game goes on; a damaged file already in `tools/bin` is deleted and fetched again or refused | no |
| 10 | PATH order seen by a fake winetricks that prints `$PATH`: `tools/bin` first, then Wine's bin, then the search path; no write outside the data folder (a check on the temp tree); `W_CACHE` is the app folder | no |
| timeout | a fake that sleeps, the limit set to a second: the child is ended, `wineserver -k` is called, cause `timeout` | no |
| system tool | fetch fails but a fake `cabextract` is on the search path: the verb runs | no |
| UI | the card text and menu item (Designer's spec): component tests of the touched components | no |
Needs a real machine (the user, not claimed): BlazBlue Centralfiction twice on a Mac without cabextract (arm64); the x86_64 slice (on an Intel Mac, or under Rosetta, which proves the slice but not an Intel machine); that the fetched binary starts without a Gatekeeper prompt; winetricks really finding our cabextract (`command -v`) and both verbs passing with it; offline first launch; a clean-Mac footprint check (including winetricks's own config folder, 5.3); the 900 s limit against a slow network; the real timing of the checksum check.

## 11. What the Engineer can start now, in parallel (no waiting)
Under the design as Proposed (ADRs are approved before merge, not before a plan and tests):
1. Mark parse and write, engine key, the new `pending_base_verbs` rule, the content-compare of "marks changed", the old-file tests (section 3). Pure code.
2. The bounded logged runner, the log file with caps and redaction, the PATH order, `W_CACHE` (section 4, 5.3).
3. The retry operation and `pc_base_status` in the adapter and port, with fakes (section 5); the IPC commands after the Designer's words exist.
4. `cabextract.rs` with a fake fetch and test pins (section 6.1): the logic is independent of where the binary comes from. Only the real URL and SHA-256 constants wait for Q-07 and for the build.
Waits: the real pin constants (Q-07 and the build); the words of the notice and the menu item (Designer); the THIRD-PARTY-NOTICES row's values (after the build; the PM or domain expert checks the licence wording before merge); the guide text (BA with the Designer).

## 12. Risks
| Risk | Effect | Handling |
|---|---|---|
| The marks-changed compare stays a length compare | A repeated failure is not written | tested (3.3, 10) |
| A hung winetricks leaves children | Minutes lost, stray processes | limit and `wineserver -k`; children of the script not process-group-killed (accepted, said above) |
| Option A's host is private or moves | The download fails for everyone | confirm that the repository is public; the pin is checked, so the worst case is the message of REQ-BASE-08 |
| Licence reading differs (v2+ or v3+) | Wrong notice | state both, comply with the stricter, confirm before merge |
| New pinned third-party code runs as the user (ARCHITECTURE line 182) | Same class of risk as winetricks and Wine | hash pin, size cap, never run before the check, no archive to unpack |
| Engine key built from the modification time | A touched engine file causes one extra try | harmless, once |

## 13. Not verified
Nothing was built, compiled or run; no cabextract binary was built or run, so "one universal binary works on both CPUs and starts without a prompt" is not proved. I did not read all of `wine_installer.rs`; the claims in section 2 are for the lines named. I did not check the sizes of the corefonts and vcrun2015 downloads, whether the test helpers are `cfg(unix)`, the Homebrew and conda listings beyond the fields I read (they can change), or whether the repository is public. The Tauri side of the commands (`pc.rs` and `launch.rs`) was read only in `launch.rs`. The licence reading is mine and not legal advice.

## 14. Rulings on the Engineer's report (backend at head 959eb43 of eng-base-retry; I read the worktree only at the points named)
| # | Question | Ruling |
|---|---|---|
| 1 | Engine key without the engine id | Accepted. Every engine lives in its own folder (`engines/<id>/...`) or is the system Wine at its own path, so the wine path already tells engines apart; the id adds nothing and `WineEnv` has none. Section 3.1 is changed to hash `<wine path>\n<mtime>`. Two different engines at one path cannot exist at one time |
| 2 | The base check is reached at a later launch only through `apply_profile` (a game with a profile) | Accepted, with a limit that is stated, not hidden. Why: before this change a later launch ran the base step only for a game with a profile (the same path), and the first set-up and the install run it for every game; REQ-BASE-06 says this item does not change which games get the base step, and REQ-BASE-05 says a game that succeeded before starts as today. Running the check at every launch of every folder game would change that rule (and add minutes at launch for games that are `nobase`-like but unmarked, which is BASE-PREINST's question). Consequence: a game with no `profile.json` gets the automatic engine-change try and the one extra Q-05 run only when its recipe revision changes or it is installed again; its failure is still recorded at the first set-up, shown by `pc_base_status`, and the manual "Retry Windows components" (ruling 3) works for it. A stakeholder decision is **not** needed to keep today's rule; it is needed only if the user wants every folder game checked at launch: that is a new backlog item (suggested "BASE-ALLGAMES", linked to BASE-PREINST) for the PM to raise. BA question: REQ-BASE-03 and REQ-BASE-05 say "a game"; the BA should add "that has a profile (the games that run the base step at launch today)" to the automatic parts, so the acceptance does not promise more than is built. BlazBlue has a profile, so the user's check is covered. I did not verify the count of games without a profile on the user's machine |
| 3 | `retry_base` runs `apply_winetricks` directly | Accepted, so that a game without a profile can retry. It must keep every rule of 5.2: busy guard first, `wineserver -k` of that prefix only, cache of the failed verbs only, failure marks cleared, `ready` written (content compare), the line `LINE_BASE_AGAIN`, `pc-prepared` with `baseStep` |
| 4 | Winetricks itself cannot be fetched: nothing recorded, verbs stay pending | Accepted for this item. It is not a verb failure; it costs one small failed request at the next launch, not minutes, and it heals itself when the connection returns. Limitation: no notice is shown for it. Suggested follow-up for the PM to log: record it as `tool-download` (the words "a helper tool could not be downloaded" are true for winetricks too), which is the same rule as the offline cabextract case in scenario 2. Not required now |
| 5 | Recipe verbs: cabextract is ensured, its failure ignored, the error stays an `Err` | Accepted: recipe verbs keep failing as today (REQ-BASE-05). The tool failure must be written to the log file so the reason is readable |
| 6 | The raw line `Not adding <verb>: ...` | **Not covered by the Designer's mapping, and it would be shown wrongly**: the line contains the verb name, and the UI-LAUNCHCARD rules (row 1 `corefonts`, row 2 `vcrun`) would turn it into "Installing fonts" or "Installing Windows runtimes". Ruling: change the line to a fixed text with no verb and no reason, for example `Skipping the Windows components` (none of the keywords of rows 1 to 6 appears in it; row 3 needs "winetricks"); the verb and the reason go to the log file only. `baseStep` is still set from it. The Designer (through the PM) confirms the generic row 7 ("Getting things ready") for it; a UI test that this line maps to row 7 is added. The Engineer changes `LINE_BASE_SKIPPED` and the test that pins it |
| 7 | `winetricks_run_command` builds PATH, `winetricks_command` unchanged | Accepted. Conditions: a test runs a fake winetricks through `winetricks_run_command` and sees `tools/bin` first, then Wine's bin, then the search path (the existing test of `winetricks_command` stays as it is); `winetricks_command` has no other caller that runs a verb (read in the worktree: callers at 2392, 2576 and the test at 5835 only) |

BA question for REQ-BASE-06 (from ruling 2): please confirm the wording above; no change of which games get the base set is made by this item.
