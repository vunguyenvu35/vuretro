---
id: TEST-STEAM-1-S3-r4
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md, r4 section (head 489f9b5, code 84be693, red d9b2fa5, on top of 70a899b);
  ADR docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md; tech design docs/03-design/STEAM-1/tech-design.md "Revision 2026-12-22 (G-1 B2)";
  rounds r1-r3 of this item (this folder)
links: STEAM-1; ADR-011; CD-030
---
Role: tester

# Test report — STEAM-1 slice 3 (Play through Steam) r4 (ADR-011 T1)
- Build tested: 489f9b5 (code 84be693), from a clean `git archive 489f9b5` extract (`steam-tests/out/x-489f9b5`). The extra cases ran in a second copy (`out/x-489f9b5-extra`), never in the worktree.
- Environment: macOS Darwin 27.2, one machine.
  - Own cargo target folders (`target-s1`, `target-s1-tauri`; PRO-35/CD-031), `CXXFLAGS` set.
  - No Wine, Steam or game started; no Steam was running.
  - The only processes I started were two short-lived `/bin/sh -c 'exec 3<file; sleep 2'` children, waited for by the test.
- Intake (PRO-34): worktree `git status` empty, HEAD 489f9b5. Diff since r3: `crates/library` (Cargo.toml, `steam_play/*`, new `tie_macos.rs`), both `Cargo.lock` files (one `"libc"` line each), and the handoff.

## 1. Verdict: PASS (of 489f9b5, for what can be tested without a running Steam)
0 blocker, 0 major, no new defect. Every point the PM asked me to test holds, both under the Engineer's tests and under my 7 extra cases (4.2). The unsafe code reads correct (4.1). Three program-path limits and one caching observation are recorded for the TA (section 5); none is a defect against the design as accepted.

Conditions:
- The tie against a real running Steam and game is still unverified; it is the separate check the PM named.
- Merge order is unchanged (CD-030 and ADR-011: slice 1 first, this rule replaces slice 1's probe at the slice 3 merge).

## 2. Checks (scoped, CD-006)
Rows matched: `crates/**/*.rs` (library), `crates/*/Cargo.toml` (library), and `Cargo.lock` / `src-tauri/Cargo.lock` (one dependency line). core and play are not touched; they are library's dependencies, not its dependents.

| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo check --workspace --all-targets` (root `Cargo.lock` row) | run: ok |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: 544 pass (+15 ignored), 72 pass (+1 ignored). Same as the handoff |
| `cargo test -p vuretro-core --test architecture` (`Cargo.toml` row) | run: 4 pass |
| The real-descriptor test, by exact name: `the_descriptor_reader_lists_a_file_this_process_holds_open --exact` (it is a normal macOS test, so it also ran in the suite) | run: pass |
| Ignored `real_probe_timing`, by exact name with `--exact` (read-only process list) | run: pass. 710 processes, one probe 13.8 ms cold and 13.0 ms warm (debug build, no Wine program running), inside the 20 ms budget |
| Ignored `real_tie_on_the_g1_prefix` | skipped: needs a running Steam; the PM checks it separately. No broad `--ignored` filter was used anywhere |
| `cargo clippy` + `cargo test` in src-tauri (path dependent of library; its lock changed) | run: clean; 14 pass |
| Extra cases r4 (`tx4_*`, 7) | run: 7 pass (4.2) |
| core and play tests, UI | skipped: not touched, and not dependents of library |

## 3. Defects
None new. Slice 3's defect list stays empty (DEF-STEAM3-01..05 closed in r2/r3).

## 4. Beyond the suite
### 4.1 The unsafe code, read (`tie_macos.rs`)
- **Struct layout.** I added up `vnode_fdinfowithpath` field by field against `<sys/proc_info.h>`:
  - `proc_fileinfo` is 24 bytes (u32, u32, off_t, i32, u32).
  - `vinfo_stat` is 136 bytes: u32 dev, u16 mode, u16 nlink, u64 ino, u32 uid, u32 gid, 8 x i64 times, i64 size, i64 blocks, i32 blksize, u32 flags, u32 gen, u32 rdev, 2 x i64 qspare.
  - `vnode_info` is 152 bytes (+ vi_type, vi_pad, fsid 2 x i32); `vnode_info_path` is 1176 bytes (+ 1024 path).
  - The total is 1200 bytes, which the compile-time `assert!` pins. Alignment under `repr(C)` gives no padding surprise.
  - The layout also works in practice: a real descriptor read, of the test process itself and of my child process, returned the right path.
- **The descriptor list.**
  - A first `proc_pidinfo` with a null buffer gives the size needed. `needed <= 0` returns `None`.
  - The buffer has room for `needed / entry + 32` entries. `bytes` is converted to `c_int` with an overflow check.
  - `set_len` takes the count of whole entries actually written (`got / entry`), capped at the capacity, and comes after the write. Uninitialised memory is never exposed, and a partial tail is ignored.
- **Each descriptor.**
  - Only `PROX_FDTYPE_VNODE` descriptors are asked.
  - `info` is zeroed, which is valid for an all-integer struct.
  - A read that returns anything but the full 1200 bytes is skipped, so short reads cause no undefined behaviour.
  - The path is read only after a NUL is found inside the 1024-byte array, so `CStr::from_ptr` cannot run past its end. Non-UTF-8 and empty paths are dropped.
- **PID values.** A PID that does not fit `c_int` returns `None` (tested with `u32::MAX`). PID 0 returns `None`.
- **Server name.** `server_dir` uses `stat` dev and ino with `{:x}`, which matches Wine's `server-%llx-%llx`; the Engineer's real test checks it against a real folder. Only paths are read; no file is opened.

### 4.2 Points the PM asked for (Engineer's tests read and run; my extras in `x-489f9b5-extra/.../tests.rs`)
- **Fail closed on every error path** (`tx4_tie_fail_closed_and_caching`): with no server directory, nothing is ours and no descriptor is read. Unreadable descriptors are not ours. A dead PID, PID 1 (another user's `launchd`), PID 0 and `u32::MAX` all give `None` (`tx4_real_descriptors_of_a_child_and_of_another_user`). On a platform other than macOS, `server_dir` and `descriptor_paths` are `None`.
- **Another prefix with identical Windows paths but a different server is never ours, and Stop signals nothing there** (`tx4_another_prefixs_steam_and_game_are_never_touched`). Another app's `steam.exe`, its helper and its copy of the game run from the start:
  - `steam_running()` is false and Play starts our Steam.
  - Only our game (pid 200) is followed.
  - Stop sends only `SIGTERM 200`. Nothing reaches pids 900-902.
  - The Engineer's `stop_re_ties_a_pid_before_the_kill_and_spares_another_prefixs_process` covers the same case for a reused PID.
- **PID reuse with a new start time is re-scanned:** a reused PID gets one fresh descriptor read and the other prefix's verdict. A prefix made again (a new inode, so a new server name) invalidates the old verdict. A PID gone from a full list is forgotten and read again when it reappears.
- **The three required classify rows** (TD revision step 3): `SteamService.exe /installscript …\common\Spacewar\…` and `gameoverlayui64.exe -pid … -gameid 480` are Other, and `steam.exe -applaunch …` is Steam (Engineer's rows, run). My additions:
  - A process whose arguments name the game folder (`cmd.exe /c …\common\My Game\x.exe`) is Other.
  - `steam.exe -applaunch 1 <game path>` is Steam.
  - `common\My Game 2\x.exe` against the `My Game` folder is Other.
- **`program_of` on split and whole-string command lines:** whole-string, split and quoted forms with spaces (`"C:\…\My Game\bin\My Game.exe" -windowed`) give the right program and classify as the game (`tx4_program_of_shapes`; the Engineer's test covers `a.exe.d\b.exe` and upper-case `.EXE`). Limits are in section 5.
- **Stop re-ties before SIGKILL** (`tx4_stop_kills_only_what_is_still_tied`): if a PID's process changes (a new start time) and its descriptors can no longer be read, only SIGTERM is sent. If it is still ours with the same start time, SIGKILL follows after the grace.
- **wineserver is never a candidate:** a Unix-path `wineserver`, `/bin/zsh` and a Unix-form `.../steam.exe` are not candidates, and their descriptors are never read (read count 0).
- **"Not ours" is cached only after 5 s:** a process 3-4 s old that holds another server is asked on each probe, and once it reaches our server it becomes ours. A settled "not ours" (≥ 5 s) is cached with no further reads. "Ours" is cached at once.
- **The steam.log probe lines carry numbers only:** "Play: the first process probe took N ms" and "Play: K process probes, the slowest took N ms" (`game.rs`). The Engineer's test checks there is no `/` or `\`. By reading, the format strings hold only integers.
- **`tx4_held_by_is_exact_consecutive_and_per_uid`:** the match needs the exact component pair `.wine-<uid>/server-<dev>-<ino>`. It holds under `/tmp` and under `/private/var/folders/...`. Another uid, a longer or shorter server name, non-consecutive components, upper case, or the two run together in one component do not match.

## 5. Observations for the TA (not defects)
1. **`program_of` limits** (`tx4_program_of_limits_report`):
   - A folder name containing `.exe ` (`common\Run.exe Edition\game.exe`) yields `…\Run.exe`, so such a game would not be seen.
   - A command line split on spaces (`["C:\Program", "Files", …]`) gives none.
   - An `.exe` followed by a tab gives none.
   - The real shape on Sikarugir was not recorded at G-1; the real-Steam check should log `cmd` for `steam.exe` and the game once.
2. **A descriptor read that fails for a process ≥ 5 s old is cached as "not ours" until that PID goes.** This fails closed, so it is safe. A transient failure on a live `steam.exe` would hide Steam for its whole session (Play would end `steamDidNotStart`). I saw no transient failure: own-user reads succeed and dead PIDs fail. Option: cache only a positive "holds another server" verdict, not a read error.
3. **Sockets and mapped regions are not read.** The tie needs the `tmpmap-*` files to show as vnode descriptors. The TD names `PROC_PIDREGIONPATHINFO` as the fallback if a real game holds them only as mappings; that is not built. The Engineer read this for `steam.exe` and a helper, not for a game, so the real-Steam check should confirm the game process is tied.

## 6. Not run, and why
- The tie on a running Steam and game (`real_tie_on_the_g1_prefix`): Steam was not running; the PM checks it separately.
- G-1 B0/B3/B4 and R-3 (play time, lock and Stop with a real game, probe cost with many Wine processes); other Wine engines than Sikarugir.
- Other OSes: the non-macOS path is checked by reading only (returns `None`, fail closed).
