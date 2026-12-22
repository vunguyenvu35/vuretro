---
id: TEST-STEAM-1-S1-r1
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1.md (branch feature/STEAM-1-slice1-setup, head a42c53a);
  spec docs/01-business-analysis/spec/steam.md; tech design docs/03-design/STEAM-1/tech-design.md (as at c0e7190, and the revision of 2026-12-22 in main 8c28a37);
  screen spec docs/03-design/STEAM-1/screen-spec.md (main checkout, with the restated VST-3/VST-3b); mockups docs/03-design/STEAM-1/mockup/*.png;
  docs/06-governance/process.md ("Which checks to run", PRO-34, Design gate); test plan docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md
links: STEAM-1; DEF-STEAM1-01..04 (this folder); CD-029 (merge after G-1 items 1-2)
---
Role: tester

# Test report — STEAM-1 slice 1 (Setup + Open Steam) r1
- Build tested (commit): a42c53a (code 896b038, tests-first 9d6ffa5, base main c0e7190), as a clean `git archive` extract in the scratchpad (`steam-tests/out/x-a42c53a`); extra cases in a second extract (`out/x-extra`), never in the worktree.
- Date: 2026-12-22. Environment: macOS Darwin 27.2, x86_64 Rust toolchain, own cargo target folders (`steam-tests/target-s1`, `target-s1-tauri`), `CXXFLAGS=-isystem <sdk>/usr/include/c++/v1`; Node 23; headless Chrome for the page probes and ui-shots. No Wine, Steam, Valve download or real app run.
- Intake (PRO-34): `git status --porcelain` of the worktree empty and HEAD = a42c53a when the extract was made (`start.sh` checks both). During the round the Engineer began r2 work in the worktree (uncommitted changes to guard, setup, real, engines, steam.js…, matching the TA's D1/D3/D5 rulings). That is after intake and not a defect against this handoff; none of it was read as the subject of this test and none of it is tested here.

## 1. Verdict: PASS (of a42c53a, for what can be tested without a real Steam)
0 blocker, 0 major; 3 minor and 1 trivial defect (DEF-STEAM1-01..04). Every scoped check is green, every Engineer test passes, 14 extra Rust tests (13 adapter, 1 core) and 12 extra UI-store cases pass, with their measured behaviour recorded as findings, and all slice-1 screen criteria were measured on the real page. Conditions: (a) merge still waits for gate G-1 items 1-2 (CD-029; section 5); (b) the D1/D3/D5 rework the Engineer has already started is new code and needs its own round (r2) before merge; this PASS does not cover it; (c) DEF-STEAM1-01 must be closed before slice 2 sends Steam-file paths through the guard.

## 2. Figures: run / passed / failed / skipped, by group
Scoped checks (CD-006; changed: crates core + library (Rust), src-tauri, ui/src, scripts/*.mjs, package.json, docs). Run in the clean extract:

| Check | Result |
|---|---|
| `cargo fmt --all --check` (root) and `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` (changed crates + core's direct dependents play/runner; runner also depends on library) | run: clean (only the C warning of the third-party `minifb` build script) |
| `cargo test -p vuretro-core -p vuretro-library` | run: all pass — 93 (+1 ignored), 4, 122, 529 (+13 ignored), doc-tests 0 failing; the same figures as the handoff. With my own target folder the library doc-test step compiled (the handoff's shared-target doc-test issue did not show) |
| `cargo test -p vuretro-play -p vuretro-runner` (dependents; `ports.rs` changed: `SteamHost` added, `GameProcess` unchanged — run by judgement) | run: 107 pass, 72 pass (+1 ignored) |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | run: clean |
| `cargo test --manifest-path src-tauri/Cargo.toml` (whole crate: `main.rs` changed, quit hook) | run: 15 pass (3 Steam: supervisor gap, quit step, issue for the page) |
| `node --test` on the touched UI tests and every test importing a touched module (SteamDialog.render, steam, QuickExitCard.render, SystemFilter.render, library, quickExit, launchcard, baseRetry, pcwizard.render, pcIcons.wiring, pcIcons) + `scripts/ui-shots.test.mjs` | run: 218 pass, 0 fail |
| `npm run build` | run: ok, no warning |
| ui-shots, the 10 slice-1 scenarios at 1280x800, 720x800, 1000x640 | run: 30/30 ok (pictures in `steam-tests/out/shots-ui/<size>/`) |
| ui-shots regressions: `settings:data`, `sidebar:expanded`, `sidebar:rail`, `sidebar:expanded-narrow`, `library:menu:normal`, `home:open`, `library:quick-exit:steam` | run: 7/7 ok |
| Static audit (`static-audit.sh`) | run: every hit read and judged; no finding (section 4.6) |
| Not run (CD-006, not asked "test all"): `cargo test --workspace` (settings, controls not changed and not dependents), the whole `npm test`, other ui-shots scenarios | skipped: out of scope |

Probes on the built page (headless Chrome, mock backend): `probe-s1.mjs` 146 checks (126 pass, 13 FAIL, 7 for judgement) → every FAIL traced: 1 is the old VST-3 wording (restated by the Designer; re-measured), 12 were faults of my harness (a box key overwrote the button text; sign-in/ready/failed are reached by pressing "Set up Steam" in the intro, not by the route alone; the Disk-space label selector) → re-measured in `probe-s1b.mjs` 69/69 pass; the 7 judgement rows judged (section 4.4). `probe-s1c.mjs` 3 checks: 2 FAIL (VST-20, VST-25 → DEF-STEAM1-02), 1 pass. `probe-s1d.mjs` 5/5 pass. UI-store harness (`steam-store-harness.mjs`, the real `steam.svelte.js` compiled by Svelte, stub API) 12/12 pass.

Extra Rust cases (throwaway, in `out/x-extra`): 13 adapter cases + 1 core service case, all pass as tests; their printed findings are in section 4. Mutation checks: 7 mutants, 5 killed by the Engineer's tests; 2 survived (section 4.5).

## 3. New, closed and open defects (by severity)
| ID | Severity | Summary |
|---|---|---|
| DEF-STEAM1-01 | minor (security, defence in depth) | The guard lets `steamapps/../config/...`, a symlinked file, and `localconfig.vdf` through; shown by reading a `Steam/config/loginusers.vdf` sentinel through a linked `state.json`. Not reachable in slice 1 (only three fixed app paths are read); must be fixed before slice 2 |
| DEF-STEAM1-02 | minor (visual) | VST-20/VST-25 fail: the current and the failed step labels are `--muted` instead of `--text` (CSS specificity) |
| DEF-STEAM1-03 | minor (functional) | The guard over-matches a data folder under `Steam/config|logs|userdata` (and a game folder named `Steam`): `state.json` is refused, setup never completes there |
| DEF-STEAM1-04 | trivial | `make_prefix`'s doc comment moved onto the new `make_prefix_at` |

None closed (r1). Out of scope, for the backlog (PM, not fixed, not a STEAM-1 defect): `ui/src/App.svelte` `onMount` calls `api.onPcPreparing(onPreparing)` and `api.onPcPrepared(onPrepared)` but neither name is imported (since 8c236e1, BASE-RETRY, 2026-12-15; same on main c0e7190 and 8c28a37). Every page load throws `ReferenceError: onPreparing is not defined` (seen in the probe console), which aborts the rest of `onMount`: the listeners for pc-prepared, covers/icons updated, the app menu, core download progress, covers done, native install log, and `startGamepadNav` are never set up, and the cleanup is never returned. `initSteam()` runs before that line, so STEAM-1 is not affected. Seen in the browser build with the mock; not seen in the Tauri app (not run), but the bundle is the same.

## 4. Beyond the suite: extra cases, a real run of the game or app
### 4.1 The Engineer's tests changed after the red commit (judged)
- Core `ProgressGate` (700 → 400 ms "too soon", plus 520 ms "passes"): legitimate. 260 → 700 ms is 440 ms, more than the 250 ms `PROGRESS_GAP` the same test asserts, so the red input contradicted its own rule ("at most four a second"); the expected outcome (refused) is kept, and the added 520 ms pass makes the test stronger.
- Core `a_steam_setup_does_not_take_the_one_playing_slot`: `runner_ends_after_polls = Some(1)` only lets the fake game end so `watch` returns; the asserted behaviour ("another game starts while Steam is set up") is unchanged. Legitimate.
- Library `tests.rs`: a type alias and `slice::from_ref` — clippy-only, no change in meaning.

### 4.2 Findings on the TA's open points (as built; rulings postdate the build)
- **D1 Stop during a step.** As built, `cancel_steam_setup` only sets a flag that is read between steps and during the first-start wait. Measured with a fake machine: Stop 100 ms into a 1.5 s engine download → `setup_steam` returned `cancelled` 1.41 s later (the download finished first); Stop during a 1.5 s installer run → 1.32 s later, and no `wineserver -k` was sent. On the page the dialog closes and T9 shows at once (checked), but the backend keeps the `steam` claim until the step ends: in that time the row reads "Setting up Steam…" again, a new setup is `busy` (T4) and Remove Steam answers T5b "Stop the setup first" although the person did. On a real Mac this can last the whole 219 MB engine download or up to 120 s of installer. Note for the PM: the tech design the slice was built to (c0e7190, 3.1) already said "`wineserver -k` for the Steam prefix to end a running step" (while its 7.1 row said "stops at the next step boundary"); the D1 revision now requires both. Recorded as a finding as instructed; if it is not covered by the r2 rework, I would raise the missing `wineserver -k` as a defect against TD 3.1.
- **D3 Remove with no `state.json`.** As built, `state.json` is first written when the `engine` mark is kept (after the engine step), before the prefix exists; so a failure at `windows10` leaves a folder with `state.json` and Remove Steam succeeds (measured); a failure at `engine` or `space` leaves no `native/steam/` (measured). A folder with other content and no `state.json` is refused and kept byte-identical (right under the ruling); a folder holding only `state.json.tmp` is refused (the ruling says accept; crash-only case). `state.json` is not written "after space, before engine" as the ruling says.
- **D5 Guard.** Case-insensitive: yes (`Config/LoginUsers.VDF`, `SSFN9`, `Logs/x.txt`, `local.vdf` all refused). Under-match (security): DEF-STEAM1-01. Over-match: DEF-STEAM1-03. A game's own `.../common/Game/config/a.ini` is allowed (right).
- **Dialog to "ready" by itself** (TA open question, slice 1 "UI listens"): as built the dialog does not change phase on `steam-state`; it stays on "Sign in to Steam" (the handoff says so; slice 1 never reports `ready`).

### 4.3 Extra adversarial cases (all run, fake machine, temp folders)
- Installer (ADR-009): body of exactly 8 MiB with its hash pinned → runs; 8 MiB + 1 → `installerUnverified`, never run; empty body and one byte changed → `installerUnverified`, never run, `drive_c/steamsetup` absent.
- Remove Steam: `native/steam` as a symlink → refused, target untouched; as a file → refused; links inside the prefix to a folder and a file outside → outside kept byte-identical; `native/pc/<game>` kept; the sweep deletes a real `.steam-del-1`, keeps a file named `.steam-del-x` and the target of a `.steam-del-link` symlink; three set-asides in the same second get `-1`, `-2` suffixes, no clash.
- Probe: `WINEPREFIX=.../prefix2` and a command line under `prefix2` are not ours; a trailing slash and upper-case `STEAM.EXE` match; the Unix form `.../drive_c/.../steamwebhelper.exe` matches by command line; a Steam under a game prefix is not ours.
- `state.json`: empty, not JSON, a directory → `notSetUp`; unknown fields and an unknown mark ignored (`stopped`); `version: 2` → `incomplete`, setup refuses `other` and the file is byte-identical.
- A `state.json` linked to a credential-named file: opened (DEF-STEAM1-01) but nothing of it reached `steam.log` or `steam-setup.log`.
- Core: a quit during a setup that has no Wine process yet → `steam_needs_shutdown` true, `steam_status` `settingUp`, Remove/Open/second setup `busy`, `steam_shutdown` → setup `cancelled`, claim released, the next setup runs.
- Command environment (A6, read): `Built::command()` sets `WINEPREFIX`, `WINEDEBUG`, `WINEDLLOVERRIDES`, `DYLD_FALLBACK_LIBRARY_PATH` and the machine variables explicitly but does not clear the inherited environment, so a stray parent `WINESERVER`/`WINELOADER` would reach Steam's processes. The same as every other Wine launch in the code (no `env_clear` anywhere) and not required by the tech design; an observation, not a defect.

### 4.4 Screens (Design gate): real page vs mockup and screen spec
Measured on the built page (mock routes `#steam=`): VST-1, VST-6 (no Steam text without setup, expanded and rail), VST-2, VST-3 restated (a: padding 9 10 9 10, 13 px, Inter, 400, 18.85 px, gap 10, radius 8, icon 16x16 equal to the Windows row; b: left 19, width 185, icon 29, text 55 equal; c: 36.84 px row, 18.84 px span, in SM1, SM2, SM3), VST-3b (sidebar 180 px, SM2 wraps to 2 lines, 55.69 = 18 + 2 × 18.85, no clipping), VST-4 (hover = accent 12 % over the menu's `--surface-2`, colour `--accent`, same as the Windows row), VST-5, SM1t/SM3t, VST-7 (`#steam=nonmac`: no row, no Disk-space group), VST-8..11, VST-12 (gaps 16 / 16 / 24), VST-13..17, VST-19, VST-21, VST-22 (engine 40 %), VST-23, VST-24, VST-26 (alert, 16 px, `--bad`), VST-27 (also with a 128-character path: wraps, no overflow, selectable), VST-28..33, VST-63 (SR1, SR2, SR3 "Steam"), VST-64 (equal to Clean), VST-65 (sorted by size), VST-66, VST-67, VST-68 (T5b without a confirmation, in the UI-store harness: the mock shows no Disk-space group during a setup), VST-70, VST-71, VST-72 (contrast ≥ 4.5), reduced motion (spinner and bar still, bar 60 %), Stop setup on the page (closes, T9, row back to SM1), the `incomplete` intro line, at 1280x800, 720x800 and 400x800 for the dialog states. All pass except VST-20 and VST-25 (DEF-STEAM1-02).
Compared by eye: my `steam-working`, `steam-failed` (1280x800) with `mockup/setup-working.png`, `mockup/setup-failed.png`: same layout, sizes, chip, steps, notice, log row and buttons; differences: the current/failed label is grey instead of white (DEF-STEAM1-02); the failure kind differs (mock route `noWindow` vs the mockup's "closed right after it started": content, not a defect); the path wraps at a space rather than mid-word (both allowed by "wraps anywhere").

### 4.5 Mutation checks (7 mutants, in `out/x-extra`, restored after each)
Killed: guard name list without `loginusers.vdf`; installer accepted without the pin check; `-login` added to the plain start; probe command-line match without the trailing `/` (prefix2); Windows 10 not re-run after a winetricks verb. Survived: (1) the sweep's "real directory, not a link" check → equivalent in effect (`remove_dir_all` removes a link itself and fails on a file; my extra case confirms nothing outside is touched); (2) `steam_needs_shutdown` without the "setup holds the claim" part → no Engineer test covers the handoff's own point 4 (quit during a setup before any Wine process); my extra core case covers it and passes. A test gap, recommended to add, not a defect.

### 4.6 Static audit (read and judged)
No `-login` outside a comment and a test assertion; no credential path named outside the guard; the only non-guard file access in the adapter is `read_dir(native)` in the sweep (a listing, not a file read); no shell, `env`, `nohup`, `open` or `/usr/bin` launcher in the Steam path (the one `open -R` hit is the existing Show-in-folder in `platform.rs`); every process goes through `command::build`; no `engine_for`/profile in the Steam path; one Valve URL (the pinned installer); no URL in the UI strings (the `RAW_MARKERS` list is a filter); `wineserver -k` only in the shutdown/remove path; no `<input>`/`<textarea>` in the Steam dialog; no Steam binary in the tree; `with_steam` only under `cfg(target_os = "macos")`.

## 5. Not run, and why
- Anything with real Steam, Wine, Valve's CDN or the engine download (not allowed to run a downloaded program; no account): G-1 item 1 (sign in in Steam's own window on the Sikarugir prefix this setup makes: Windows 10, sandboxed folders, `mscoree,mshtml=`), G-1 item 2 (the library page draws after sign-in); also for G-1/R-1..R-5: that sysinfo reads `WINEPREFIX` from Sikarugir's processes (else the command-line fallback), the real process names (`steam.exe`, `steamwebhelper.exe`), the first start within `FIRST_START` (300 s), `winecfg /v win10` leaving `ProductName "Microsoft Windows 10"`, ADR-009's pin still matching Valve's current `SteamSetup.exe` (D7), `-shutdown` closing Steam within 20 s and no process left after quit (R-4, ≤ 35 s, `real-r4-leftovers.sh`), the space freed by Remove (R-5), whether Steam writes an account name to its stdout, which goes to `steam.log` (`real-cred-sentinel.sh`), and Open Steam bringing the running window forward.
- A real run of the vuretro app (Tauri): the quit hook through Cmd+Q, `steam-state` events from the supervisor thread, toasts and Show in folder in the app. Only the pure `quit_step` and the core shutdown order were tested.
- Windows and Linux builds (REQ-STEAM-01): not built; only the `nonmac` mock route and the `cfg(target_os = "macos")` wiring were checked.
- Other Macs, Apple-silicon runs, other macOS versions.
- The VST rows of slices 2 and 3, VST-18 (deferred in the spec).

## 6. Traceability: requirements covered, not covered
| REQ | Covered by (run) | Not covered |
|---|---|---|
| 01 macOS only | Engineer tests; `nonmac` route (VST-7); static audit | other-OS builds |
| 02 one Valve URL, no binary | Engineer test; static audit | — |
| 03 no source/crack text | VST-70; static audit | — |
| 04 one action, Sikarugir, Windows 10 last, verify before run | Engineer tests; installer extras; mutants | real `winecfg`, real installer (G-1) |
| 05 free space | Engineer tests; D3 extra (`space` leaves no folder) | real volume figures |
| 06 progress, app usable, one setup | Engineer tests; VST-19..23, 32; extra core busy case | — |
| 07 retry / resume | Engineer tests; D3 extras; extra core case | D1 (finding 4.2) |
| 08 credentials | Engineer tests; guard extras; static audit; VST-71 | DEF-STEAM1-01; real Steam stdout (G-1) |
| 09 Ready without credentials | probe extras | signed-in check (slice 3) |
| 10 / 10a one shared setup, no account UI | Engineer layout tests; VST-71, VST-1 | — |
| 11 Steam for Mac untouched | Engineer test (`mac_steam` fixture) | a real Steam for Mac |
| 14 Open Steam | Engineer tests; UI-store harness (T7/T10) | real window forward (G-1) |
| 22 self-updates | read only (nothing pins client files) | real |
| 23 space | Engineer storage test; VST-63..65 | R-5 |
| 24 failure messages | Engineer + UI tests; VST-26, SF5; raw-string rejection → `other` | — |
| 25 Remove Steam | Engineer tests; remove extras; VST-63..68 | R-5 real |
| 26 close on quit | Engineer tests; tauri `quit_step`; extra core case | real Cmd+Q, R-4 |

## 7. Residual risks and recommendations
- Before merge: r2 for the D1/D3/D5 rework already in the worktree (new code; Stop must end downloads and Wine steps, `state.json` first, the guard by the Steam root with `..` and links refused), then G-1 items 1-2 (CD-029).
- Fix DEF-STEAM1-01 and DEF-STEAM1-03 in the D5 rework; add the D5 cases of the tech design's section 10.
- Add an Engineer test for `steam_needs_shutdown` during a setup with no process (surviving mutant 2).
- Add a colour check of the current/failed step to `steamDialogProblems` (DEF-STEAM1-02 slipped past the ui-shots judgement).
- PM: log the `App.svelte` `onPreparing`/`onPrepared` ReferenceError (section 3) in the backlog; it disables listeners and gamepad navigation on `main` today.
- Scratch evidence (not in the repo): `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/` (`rust-a42c53a.log`, `probe-s1.log`, `shots-s1/`, `shots-s1b/`, `shots-ui/`), probes `probe-s1b.mjs`, `probe-s1c.mjs`, `probe-s1d.mjs`, `steam-store-harness.mjs`, `tester_extra.rs`.
