---
id: HANDOFF-STEAM-1-slice1-r2
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/03-design/STEAM-1/tech-design.md ("Revision 2026-12-22": D1, D3, D5, open question), docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice1.md (must-fix 1-6, should-fix 1-7), docs/05-quality/reports/tester/2026-12-22-DEF-STEAM1-01..04
links: docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1.md (r1)
---
Role: engineer

# Handoff — STEAM-1 slice 1 r2 (design revision, TA conformance fixes, DEF-STEAM1-01..04)
- Branch: `feature/STEAM-1-slice1-setup`, worktree `.claude/worktrees/eng-steam1`. New commits on top of a42c53a, no history rewritten: f9ee9ff (tests first, red), 1575244 (code), 5e33009 (DEF-02 check, red), 8898cfa (DEF-02 fix), then this report (docs only; the head is the commit that adds it, its parent 8898cfa is the last code). Environment: macOS (Darwin 27.2, x86_64 toolchain), Chrome headless.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on clean `git archive` extracts, cargo target folders of their own in the scratchpad: at 1575244 (last Rust change) fmt, clippy root and src-tauri, tests root and src-tauri, the STEAM-1 node tests (126) and `npm run build` all ok; at 8898cfa (only UI, scripts and PNGs changed since) `node --test scripts/ui-shots.test.mjs ui/src/lib/steam.test.js ui/src/components/SteamDialog.test.js` 121 pass, 0 fail, and `npm run build` ok.
- Merge condition unchanged (CD-029 = B): not before G-1 items 1 and 2 pass.

## 1. Done
| Item | What changed |
|---|---|
| D1 / must-fix 6, Stop mid-download | `engines::locate_or_fetch_stoppable` (an optional flag; `locate_or_fetch` passes none and is unchanged): the flag is checked after every 256 KiB chunk, and the `tar` unpacking is polled and killed on Stop. The installer is read in 64 KiB chunks with the same check. A stop is `cancelled`, never `engineDownload`/`installerDownload`. |
| D1, Stop in a Wine step | `SteamSys::run` takes the flag and the prefix's `wineserver -k`. On Stop it runs `-k`, waits for the child for up to 2 s, and answers `cancelled`. Checked after `prefix`, `windows10` and `install`. |
| D3 / must-fix 3-4 | `state.json` (`done: []`) is written once `space` passes, before `engine`. Remove accepts an empty folder or one with only `state.json.tmp`. Setup carries on in such a folder, and refuses with `other` any other folder without `state.json` (log: "…left as it is"), leaving it byte-identical. |
| D5 / must-fix 5 | `guard::is_credential(path, steam_root)` implements the exact rule: case-folded components; `..` or a relative path refused; names refused anywhere (now with `localconfig.vdf`); `config`/`userdata`/`logs` refused only as the first component under the Steam root. The readers refuse a link in the last component. |
| Must-fix 1, quit ≤ 35 s | New `limits::SHUTDOWN_KILL` 2 s, `SHUTDOWN_SETUP` 3 s, `QUIT` 35 s and `quit_steam_wait()` (15 s). Total: setup let-go 3 + `-shutdown` 10 + Steam's end 15 + `-k` 2 + `-w` 5 = 35. The wait loop never sleeps past its end. |
| Must-fix 2 | `SetupRecord::stored_version` reads `version` on its own. Another version, or a file that cannot be read → setup refuses `other`, the status is `incomplete`, and the file is never rewritten. |
| Should-fix 1 | `App::has_steam()` (no probe) is the only call on the main thread at start. The first probe runs in the supervisor thread. |
| Should-fix 2 | One `sysinfo::System` is kept in `RealSys`; `cmd`, `environ` and `user` are read with `OnlyIfNotSet`. Only processes of the current user are kept, and only the `WINEPREFIX=` entry of each environment. |
| Should-fix 3 | `steam_shutdown` waits up to 3 s for a running setup to let go of its claim, then closes Steam. |
| Should-fix 4 | The supervisor's `Waker` (a Condvar). `setup_steam` and `open_steam` wake it; after a wake the next look is at most 10 s away; the gap follows the last state seen. |
| Should-fix 5 | The prefix is made with the builder's environment (`WINEDEBUG=-all`, `WINEDLLOVERRIDES`, machine env, DYLD) less `WINEPREFIX`. |
| Should-fix 6 | `make_prefix_at` moved above `make_prefix`'s doc comment. |
| Should-fix 7 | The source scan also forbids `.read(true)`, `fs::copy(`, `read_to_end(`, `read_to_string(`, `BufReader`, `mmap` outside `guard.rs`. A new test pins the helpers outside the folder that the adapter calls. |
| DEF-STEAM1-01 | In 1575244 (D5): `..` refused, a symlinked file refused by the readers (`symlink_metadata`), `localconfig.vdf` refused anywhere. Tests `the_guard_refuses_names_anywhere…`, `the_guard_reader_does_not_follow_a_link…`. |
| DEF-STEAM1-02 | 8898cfa: `.steps li.now` / `.steps li.fail` (outranks `.steps li`) draw the label in `--text`. `steamDialogProblems` now compares the measured step colours with `--text` (test in `scripts/ui-shots.test.mjs`, red in 5e33009). PNGs re-shot. |
| DEF-STEAM1-03 | In 1575244: `config`/`userdata`/`logs` refused only as the first component under the Steam root, so e.g. `.../steamapps/common/Game/config/x.ini` is no longer refused. |
| DEF-STEAM1-04 | In 1575244 (= should-fix 6). |
| Open question (4.4) | The dialog turns from "sign in" to "ready" when `steam-state` says ready (`phaseOnState`). The menu row already follows the status. The check itself is slice 3. |

## 2. How to check (copy-pasteable, from the worktree)
```sh
P=/Users/vunguyenvu/Projects/myapp/vuretro; export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
CARGO_TARGET_DIR=$P/.claude/cargo-target/root cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=$P/.claude/cargo-target/root cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
(cd src-tauri && CARGO_TARGET_DIR=$P/.claude/cargo-target/tauri cargo clippy --all-targets -- -D warnings && CARGO_TARGET_DIR=$P/.claude/cargo-target/tauri cargo test)
npm test && npm run build
node --test scripts/ui-shots.test.mjs
node scripts/ui-shots.mjs --item STEAM-1 library:menu:steam-setup library:menu:steam-open steam:intro steam:working steam:engine steam:signin steam:ready steam:failed settings:data:steam settings:data:steam-confirm
```
New tests: core `the_version_of_a_state_file_is_read_on_its_own`, `the_quit_waits_add_up_to_the_35_seconds_of_adr_008`; service `quitting_waits_for_a_running_setup_to_let_go_before_closing_steam`, `whether_there_is_a_steam_is_known_without_looking_at_processes`; engines `a_download_stops_after_the_chunk…`, `an_unpacking_that_is_stopped…`; steam adapter: 15 more (`stop_during_*`, `state_json_comes_first…`, `remove_accepts_…`, `setup_refuses_a_steam_folder…`, `the_guard_*`, `the_installer_download_stops_between_chunks`, `quitting_gives_each_step_its_own_bound…`, `a_newer_state_file_of_another_shape…`, `the_prefix_is_made_with_the_one_builders_environment`, `only_the_wineprefix…`, `the_helpers_outside…`); src-tauri `the_supervisor_wakes…`; UI `the dialog moves from sign in to ready…`.

## 3. Self-check results — not a PASS confirmation
In the worktree, at 1575244:
- fmt (root and src-tauri): clean.
- clippy `-D warnings --all-targets`: clean for vuretro-core, vuretro-library, vuretro-play and vuretro-runner, and for src-tauri.
- Tests, all pass:
  - core: 95 + 1 ignored, architecture 4, service 124;
  - library: 545 + 13 ignored;
  - play and runner: 107 and 72 + 1 ignored;
  - src-tauri: 16;
  - `npm test`: 683.
- `npm run build`: ok.
- ui-shots: the 10 STEAM-1 scenarios at 1280x800 are ok. `steam-working.png` and `steam-signin.png` changed by a frame of the spinner.
- At 8898cfa (DEF-02), in the worktree: `node --test scripts/ui-shots.test.mjs` red at 5e33009 (1 fail), green after; ui-shots + SteamDialog render tests 114 pass; `npm run build` ok; ui-shots `steam:working steam:engine steam:signin steam:failed` ok with the colour check.
- Clean extract: see the header.
- Not run: the full suite (not asked); the 720x800 shots (the dialog layout did not change).

## 4. Spec gaps and test changes (no expected value changed)
- The Tester's extra tests (scratchpad `steam-tests/tester_extra.rs`) were only read; none was copied. My tests for the same cases are my own.
- Red test I fixed after the red commit: `quitting_gives_each_step_its_own_bound…` lacked `engine_on_mac = true` in its own fixture, so the shutdown had no engine and ran nothing.
- Existing tests adapted to the new internal signatures: the guard now takes the root, `SteamSys` gained cancel/stop arguments, and `Timing` gained `shutdown_kill`.
- Under the new folder rule, `config/htmlcache/Cookies` under the Steam root stays refused (rule 4).
- The `prefix` step (template copy and `wineboot` in the shared `make_prefix`) cannot be cut midway. The flag is checked when it returns, so the ≤ 2 s bound holds for `windows10` and `install` but not for a first template build of the engine.
- The unpack stop kills the `tar` child instead of checking between entries: same bound (≤ 1 s, polled every 100 ms), and the work folder is deleted as before. In the stoppable path, tar's own output is no longer copied to the setup log.
- `Timing::shutdown_steam` is now 15 s (from `quit_steam_wait`), and `limits::SHUTDOWN_STEAM` (20 s) is its upper limit. The 3 s let-go of a running setup counts inside the 35 s.
- INTERFACE-SPEC 2.8 still says "stops at the next step boundary". As the review says, the TA will update it; the contract is unchanged.

## 5. Not verified
- Still nothing run against real Wine, Steam, the CDN or the engine download. The new stop paths are proven with fakes and with a real `sleep` child only.
- Not measured: the probe time with the kept `System`, and whether `OnlyIfNotSet` environment reads see `WINEPREFIX` of Sikarugir processes. A stalled HTTP read is cut only by the agent's receive timeout (60 s).
- `RunEvent::ExitRequested` on Cmd+Q / menu Quit: still for the Tester at R-4.
- Not done: logging the probe time to `steam.log` (the review suggests it for R-3).
- G-1 items 1 and 2 still gate the merge.

## r3 — merge of main (c038ab6) into the branch
- Merge commit **0963893** (no rebase; parents 30d738e and c038ab6). The head is the commit that adds this section.
- Conflicts resolved by keeping both sides:
  - `package.json` test script: main's `ui/src/lib/appImports.test.js` and this branch's `ui/src/lib/steam.test.js`, `ui/src/components/SteamDialog.render.test.js`.
  - `scripts/ui-shots.lib.mjs`: main's `pageErrorProblems` and the Steam helpers.
  - `scripts/ui-shots.test.mjs`: both sets of tests.
- Auto-merged and checked by reading: `ui/src/App.svelte` keeps main's `onPreparing`/`onPrepared` import and the Steam wiring; `scripts/ui-shots.mjs` runs main's page-error check on every real-page scenario, including the 10 Steam ones. None of them threw.
- Checks on a clean `git archive` extract of 0963893, cargo targets of its own in the scratchpad (CD-031) — not a PASS confirmation:
  - fmt (root and src-tauri): ok
  - clippy `-D warnings --all-targets` core/library/play/runner: ok; src-tauri: ok
  - tests: core 95 + 1 ignored, architecture 4, service 124, library 545 + 13 ignored, play 107, runner 72 + 1 ignored, doc-tests ok; src-tauri 16
  - `npm test`: 687 pass, 0 fail
  - `npm run build`: ok
  - ui-shots `--item STEAM-1` (10 scenarios): all ok, no page error
  - ui-shots `home:open home:pad` (to the scratchpad): ok
- Not run: the full suite (not asked). The merge brought no Rust conflict; the Rust checks were run because main's diff is in the merge.
