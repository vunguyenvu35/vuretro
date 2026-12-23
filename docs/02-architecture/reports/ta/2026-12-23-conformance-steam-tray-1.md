---
id: TA-CONF-STEAM-TRAY-1-r1
status: final
date: 2026-12-23
author-role: ta
sources: >
  feature/STEAM-TRAY-1 head d576dfb (code a662676), worktree .claude/worktrees/eng-steamtray, read only, nothing built or run;
  docs/08-implementation/reports/engineer/2026-12-23-handoff-steam-tray-1.md (r1, section 4);
  docs/08-implementation/reports/engineer/2026-12-23-plan-STEAM-TRAY-1.md;
  docs/03-design/STEAM-TRAY-1/tech-design.md; docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md (Accepted);
  docs/06-governance/decisions/CD-038.md
links: STEAM-TRAY-1; ADR-012; CD-038; TD-STEAM-TRAY-1; HANDOFF-STEAM-TRAY-1-r1
---
Role: ta

# Conformance review: STEAM-TRAY-1 r1 against TD-STEAM-TRAY-1 and ADR-012

This is a review note, not a PASS and not a merge decision.

**Verdict: conformant.** No code change is required. All 13 departures are accepted, and the design text now says what was built (design section 15, status `ready`). Before the merge, four things are still open; none of them is a code change (section 4).

Method: I read the diff `main...d576dfb` (engines.rs, steam/{command, client, mod, play, real, setup, engine_copy}.rs, the new tests), `guard.rs`, `remove.rs`, `wine_installer::make_prefix`, the core callers of `signed_in`, and `vendor/wine-winemac/`. I hashed the three vendored files. Nothing was built or tested, and no Wine or Steam was started.

## 1. Rulings on the departures (handoff section 4)

| # | Departure | Ruling | Reason |
|---|---|---|---|
| 1 | The patch keeps its spike name `patches/winemac-dock-hidetray.patch`; T1/T2 is vendored as `patches/winemac-tray-t1t2.patch`, marked not applied; `SHA256SUMS.txt` is verbatim | **Accepted** | `build.sh` applies only `winemac-dock-hidetray.patch` (line 21). "Not applied, not built, not shipped" is stated in `SOURCE.md`, in the variant's own header and in `build.sh`. So the source of the shipped binary is unambiguous (LGPL §6). Hashes checked: `winemac.so` `09d30282…a404`, the main patch `26199827…413e`, the variant `08871e38…8fcc`, all equal to `SOURCE.md`. File names are not a contract. A note in ADR-012 revision (b) records the name. Minor point, not blocking: the `build.sh` line of `SHA256SUMS.txt` (`af1f…`) is the pre-vendor script, and the list names files that are not vendored. `SOURCE.md` already calls the file "verbatim, spike-relative". A sentence saying the `build.sh` hash is the spike's would help a reader |
| 2 | The `build.sh` work folder is `$TMPDIR/vuretro-winemac-build` | **Accepted, on condition of M-01** | The build is out of tree with relative paths (`../src/wine-10.0`) and no `-g`, so the absolute work path probably does not reach the binary. `$TMPDIR` differs per user, though. M-01 must reproduce `09d3028268fe…a404` from the new folder. If only the path changes the bytes, the fix is a fixed folder (for example `/tmp/vuretro-winemac-build`, still `${WORK:?}`-guarded), not a new binary |
| 3 | `Action::SetAppDefault(AppExe, AppDefault)` with closed `AppExe { Steam }` and `APPDEFAULTS: &[(AppExe, AppDefault)]` | **Accepted** | Design 1.2 already asked for `(exe, AppDefault)` pairs from one const table. The section 1 text (`APPDEFAULT_EXES: &[&str]`) contradicted it and is now corrected. The closed enum is stricter than a string list. The arguments are exactly `reg add "HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver" /v <name> /t REG_SZ /d n /f`, with working folder `drive_c` (command.rs) |
| 4 | `APPDEFAULT_WRITE = 5 s` is in `steam/client.rs`, not in `vuretro_core::steam::limits` | **Accepted** | Design section 4 contradicted section 1, which says "nothing in `vuretro-core` changes". The value and its use (`run_bounded`, no cancel hook, so a Stop waits at most 2 × 5 s) match the design |
| 5 | `EngineChoice` gains `build: Option<String>` and `made_ms: Option<u128>` | **Accepted** | Internal to the adapter. No IPC, event, `GameView` or stored format carries the type, so no ADR is needed. Both fields only feed the log line |
| 6 | The log line carries `09d3028268fe` | **Accepted; the design was wrong** | `09d30282fe65` in design section 6 was a typo: it dropped `68` and moved `fe65`. The real first 12 hex are `09d3028268fe`, the same as the folder key in design 3.1. Corrected |
| 7 | Remove sets aside each marked or `.work-*` child as `native/.steam-del-engine-<t>-<n>`, and removes the folder only when it is empty | **Accepted; better than the design** | Design 3.4 renamed the whole folder and then said only marked children are deleted, which contradicts itself. A whole-folder rename would hand foreign content to `remove::sweep` (prefix `.steam-del-`, real directories only). The built form meets REQ-STEAMPATCH-16 and keeps crash safety, since the sweep still finds the set-aside children. A link at `native/steam-engine` is refused and not followed. Design 3.4 is rewritten |
| 8 | `CLONE_NOFOLLOW = 0x0001` is defined locally | **Accepted** | The value matches `<sys/clonefile.h>` (`CLONE_NOFOLLOW 0x0001`, `CLONE_NOOWNERCOPY 0x0002`). The call is `libc::clonefile(src, dst, flags: u32)` from the pinned `libc` 0.2.191. Use the crate's constant once a pinned version has it (not required) |
| 9 | Foreign entries of `steam-engine/` are logged with `log::info!`, in the app log | Accepted | `steam.log` holds only the Steam run's lines. The note repeats at each cold start, which is harmless |
| 10 | Extra fixed reason words | Accepted | Each is a fixed word plus at most an errno; no tool output; never in a `SteamIssue`. Listed in design section 6 |
| 11 | The override prunes the copy | Accepted | As design 3.2 step 1 says |
| 12-13 | Test-code changes; U-03 accepts the WCHAR spelling | No objection from architecture | Expected values are unchanged. The four allowlist additions are constants and a path. Hashes go through `guard::read_bytes` (cap 16 MB, no link, credential check), so the guard scan holds. These are for the Tester's review |

## 2. K1: the prefix-update risk from file dates

**Conformant.**
- The copy is one `clonefile(2)` call with `CLONE_NOFOLLOW` (`engine_copy::clonefile`). Clones keep timestamps, so the copy's `share/wine/wine.inf` has the stock mtime.
- Only `winemac.so` is replaced, by a new file. The tree's mtimes and `wine.inf` are untouched.
- No `cp -R` and no full-copy fallback exist. `ENOTSUP`/`EXDEV` give stock with `clone-failed (errno N)`.
- U-04 asserts the `wine.inf` mtime is equal on a fake tree with a set mtime (engine_copy.rs:534). R-01 asserts it on the installed engine (:973).
- The Steam prefix's `.update-timestamp` comes from the stock template. `Setup::prefix` keeps the stock wine for `make_prefix`. I read `make_prefix`: it runs `wineboot --init` only in the template folder and then copies it, so no process runs in the Steam prefix on stock.
- Not verified: Wine's comparison itself (from knowledge of the Wine source) and the mtime on the real 5,600-entry tree (R-01, not run). Acceptance A-5 is the run-time proof.

## 3. K2: `explorer.exe` follows the engine; one resolver covers every call site

**Conformant.** Every site that builds a command for the Steam prefix gets its wine from `SteamAdapter::engine_for`, directly or through `prefix_wine()`. It probes under `engine_lock` and then calls `ensure` when nothing runs, `look` when something does. There is no other spawn path: `command::build` is the only builder, and every `run`/`spawn`/`query` call in `steam/` takes a `Built` from it. The only other `Command::new` is test-only, in R-02.

| Site | Code | Engine |
|---|---|---|
| Setup `engine` step | `setup.rs` `engine()` → `choice()` → `engine_for` (cached per setup run) | resolved; the copy is made here |
| Setup `windows10`, `install`, and Stop's `wineserver -k` | `run_wine` → `wine()` → `choice()` | resolved |
| Setup `firstStart` | `first_start` → `start(&choice)` | resolved |
| Setup `prefix` (template) | `stock_wine()` | stock, by design (different prefix) |
| Space check | `engine_wine().is_some()` | stock presence, by design |
| Open Steam, Uninstall in Steam | `start_with` → `prefix_wine()` → `start` | resolved |
| Play: start, `-applaunch`, sign-in query | `play` → `prefix_wine()`; `PlayOps.engine`/`.wine` | resolved, one choice per launch |
| Shutdown (`-shutdown`, `wineserver -k`/`-w`), used by quit and Remove | `shut_down` → `engine_for` (a look) | resolved |
| `signed_in` | `prefix_wine()` | resolved. Its only caller, the core watch, calls it while Steam runs, so in practice it is a look and causes no clone from UI polling |
| Mac Driver value writes | `write_app_defaults(engine.wine)`, cold start only, before `steam.exe` | same engine as `steam.exe` |

- Tests: U-14 covers setup, Open Steam, Uninstall, `signed_in` and shutdown: every program is under the copy's `bin/` with its `DYLD_FALLBACK_LIBRARY_PATH`, and `make_prefix` gets stock. The Play case is at tests.rs:3537. U-10 covers no ensure while the prefix runs. U-13 covers the order and the 5 s bound.
- Remaining exposure, as the design accepts: a server adopted from before the update, or started on stock while no copy existed. It heals at the next cold start.
- Not verified at run time: that the desktop `explorer.exe` takes the starting process's engine (knowledge of the Wine source; A-1 and the CD-038 gate are the proof).

## 4. Open before the merge (none is a code change to this build)

1. **M-01** (Tester): rebuild twice from the verified tarball with the vendored `build.sh`. Both outputs must equal `09d3028268fe…a404`. This also settles departure 2.
2. **R-01..R-03** by exact name on this Mac (Tester). R-01 gives the budgets of design section 8 and the real-tree mtime.
3. **S3 docs**, which are now due because the go is given (CD-038):
   - `THIRD-PARTY-NOTICES.md` needs a Wine entry for the modified `winemac.so` (licence, source pointer, files changed, date: LGPL §2(a), ADR-012 "Build and provenance"). There is none on the branch today.
   - `SECURITY-PRIVACY`.
   - SAD 5.4, 6 and 12 (`native/steam-engine/`). The TA updates the SAD after the merge, or in S3 if the PM prefers.
   - The user-guide note.
4. **The CD-038 acceptance gate**, five checks on the packaged build, and the approval of spec `steam-engine-patch.md`.

Release-time item, not for this merge: the mirror of the `wine-10.0` tarball with the first app release that ships the copy (design 2.2 and 12). It is a publishing act for the stakeholder.

## 5. Design and ADR text updated (uncommitted, main checkout)

- `docs/03-design/STEAM-TRAY-1/tech-design.md`:
  - status `ready`; the CD-038 go and Q-A = R2 recorded;
  - sections 0, 1, 1.2, 3.2, 3.4, 4 and 6 now say what was built;
  - the reason words listed, and the typo fixed;
  - the CD-038 gate added to 9.4;
  - a new section 15 lists the accepted departures.
- `docs/02-architecture/adr/ADR-012-…md`: one "As built" paragraph under revision (b), covering the vendored file name and the tarball-SHA pin instead of a git commit. No decision changes, and the status stays Accepted.

## Not verified

- Nothing was compiled, tested or run by me. The Engineer's results (library 669 and runner 72 tests, src-tauri 29, clippy, fmt, on a clean extract) are taken from the handoff and were not repeated.
- No real engine was cloned. No Wine, Steam or app was started. K1 and K2 are checked against the code and the unit tests only.
- Linux and Windows builds were not compiled. Nearly all the new code is `cfg(target_os = "macos")`; `WinemacPairing` and `STEAM_WINEMAC` are on all platforms.
- One Mac, one engine pin.
