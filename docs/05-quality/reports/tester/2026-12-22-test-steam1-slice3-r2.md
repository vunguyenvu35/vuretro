---
id: TEST-STEAM-1-S3-r2
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md, r2 section (head e8f0199, code 64c26a2; since r1 61e1e1b: ca08c8b and 2f8cdbe red, be3bd32 backend, 1b537e6 page, 64c26a2 PNGs);
  TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice3.md (M1-M4, S1-S6, seams 4 and 8);
  designer review docs/03-design/reports/designer/2026-12-22-review-steam1-slice3.md (F-1); screen spec docs/03-design/STEAM-1/screen-spec.md (main checkout: 2.7, 2.8 busy routing, T14u/T14b, VST-42, 47b/c/d, 49b, 52b);
  round 1 docs/05-quality/reports/tester/2026-12-22-test-steam1-slice3.md and DEF-STEAM3-01..04
links: STEAM-1; DEF-STEAM3-01..05; CD-030
---
Role: tester

# Test report — STEAM-1 slice 3 (Play through Steam) r2
- Build tested: e8f0199 (code 64c26a2), from a clean `git archive e8f0199` extract (`steam-tests/out/x-e8f0199`). Extra cases ran in a second copy (`out/x-e8f0199-extra`), never in the worktree.
- Environment: macOS Darwin 27.2, one machine.
  - Own cargo target folders (`steam-tests/target-s1`, `target-s1-tauri`; PRO-35/CD-031), `CXXFLAGS=-isystem <sdk>/usr/include/c++/v1`.
  - `npm ci` in the extract; headless Chrome for the page probes.
  - No Wine, no Steam, no app run.
- Intake (PRO-34): the worktree's `git status` was empty and HEAD was e8f0199, both at intake and at the end of the round.

## 1. Verdict: PASS (of e8f0199, for what can be tested without a real Steam)
0 blocker, 0 major, 1 new minor defect (DEF-STEAM3-05). Round 1's DEF-STEAM3-01..04 are re-tested and fixed. Every TA must-fix (M1-M4) and should-fix (S1-S6) has its change and a passing test. Seams 4 and 8 are tested as far as they can be without slice 1. Seam 4 has one gap: its bound does not hold when a descendant keeps the output open (DEF-STEAM3-05). The Designer's F-1 and the new criteria pass on the real page or in the store tests.

Conditions:
- (a) Merge waits for slices 1 and 2 and G-1 (CD-030).
- (b) DEF-STEAM3-05 should be fixed before `with_reg_query` is wired at the merge.
- (c) The merge reconciliation of the three slices is new code and needs its own scoped round (TA section 7).

## 2. Checks (scoped, CD-006)
Changed since r1: crates core and library (Rust), `ui/src` (store, steamPlay, SteamWaitCard), PNGs and engineer docs. `begin` (shared by every launch) changed, so as the TA asked, all of vuretro-core's test targets and its dependents play and runner were run.

| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` | run: clean (only the third-party `minifb` C warning) |
| `cargo test -p vuretro-core -p vuretro-library` (core: unit, architecture and the whole service suite) | run: pass. Core 103 (+1 ignored), architecture 4, service 132, library 534 (+13 ignored). Same as the handoff |
| `cargo test -p vuretro-play -p vuretro-runner` | run: 107 pass, 72 pass (+1 ignored). The flaky runner env test passed first time |
| `cargo clippy` + `cargo test` in src-tauri | run: clean; 14 pass |
| `node --test`: steamPlay, SteamWaitCard.render, ui-shots.steamplay, quickExit, QuickExitCard.render, launchcard, ui-shots, baseRetry, pcIcons.wiring, shellNav | run: 200 pass, 0 fail |
| `npm run build` | run: ok |
| ui-shots: the 6 slice-3 scenarios + 7 quick-exit and `home:open` regressions (1280x800) | run: 14/14 ok. Wait card 1009-1017 ms after Play. I looked at `home-steam-wait.png`: the card is fully drawn after the fade, Play shows "Starting…" |
| Page probes: r1 `probe-s3b`, `fix.mjs`, and r2 `s3/r2.mjs` (VST-47c on every reachable entry, 49b, 47b(4), 52b) | run: see 4.2 |
| Static audit + greps (`pkill`, `killall`, `wineserver -k`, file opens, ActiveUser logging) | run: no finding (same judged hits as r1) |
| Extra Rust cases r2 (`tx2_*`, 6) and my r1 core extras re-run (`tx1_*`, 4) | run: 9 pass, 1 fail → DEF-STEAM3-05 |
| Not run ("test all" not asked): `cargo test --workspace`, the whole `npm test`, other ui-shots scenarios | skipped: out of scope |
| Slice-3 shots at 720x800 / 1000x640 / 1920x1080 as pictures | skipped as pictures; the probe measures those sizes (VST-35, 42, 43) |

## 3. Defects
| ID | Severity | r2 status | Evidence |
|---|---|---|---|
| DEF-STEAM3-01 Steam taken for the game | minor | **fixed, re-tested** | `an_install_folder_above_or_linked_to_steam_never_makes_steam_the_game` (my 4 cases, the `Steam/bin` link included), `steam_and_its_ui_are_told_by_name_before_the_game_folder`; my `tx2_install_folder_shape` (the `common` folder itself, `steamapps`, `windows`, the prefix: refused; `SteamApps/Common/<name>`: accepted) |
| DEF-STEAM3-02 another drive letter | minor | **fixed, re-tested** | `a_game_on_another_drive_letter_inside_the_prefix_is_seen`, `play_follows_a_game_on_another_drive_and_ignores_drives_that_lead_out` (Z: → `/` ignored; only `SIGTERM 200`) |
| DEF-STEAM3-03 `wine*` program | trivial | **fixed, re-tested** | `a_game_program_named_wine_something_is_the_game`, `only_a_named_wine_loader_hands_its_first_argument_on` |
| DEF-STEAM3-04 panic keeps the slot | minor | **fixed, re-tested** | my `tx1_a_panic_in_the_adapter_does_not_keep_the_lock` passes unchanged; Engineer's two panic tests (slot and open key) pass; the whole core service suite (132) is green with the drop guard in `begin` |
| **DEF-STEAM3-05** sign-in query past its bound | minor | **new** | `tx2_reg_query_bound_holds_when_a_child_keeps_the_pipe_open`: 8.58 s against a 1 s bound when the stub leaves a background child holding stdout. On success, `reg_query` joins the reader with no deadline |

### Judgement on the adapted extra cases
- **Another drive letter: faithful, and a correction of my fixture.** My r1 case had `d:` → `drive_c/Games` with a program `D:\Games\steamapps\...`, which is `drive_c/Games/Games/...`: my fixture was wrong. The Engineer's `D:\steamapps\common\Hades` is the right equivalent of `C:\Games\steamapps\common\Hades`. The test also checks that my wrong path and an unmapped `E:` path are `Other`, adds a library outside `drive_c` (E: → `libs`), and adds a full Play run in which a Z: → `/` drive is ignored. Stronger than mine.
- **Debounce: faithful, but it no longer tests the edge.** As I recorded in r1, a 4.5 s gap may end a session with 2 s probes (the ±1 s band around 5 s), so my 4.5 s "never ends" expectation was wrong. 2.5 s is safe, but it says nothing about the edge. I added `tx2_debounce_band_at_every_phase`: a 3.9 s gap never ends the session at any of 20 probe phases, and a 6.1 s gap always does. Both hold, which pins the band.
- **Other r1 extras** (probe rate, PID reuse, folder above Steam, `wine*` name): they were carried into the suite with their logic unchanged, and they pass. My r1 core extras (quick-exit boundary 14.999/15.000 s, second Play `busy`, bad keys, panic) were re-run unchanged against e8f0199 and all pass.

## 4. Beyond the suite
### 4.1 TA items (read in the diff, then tested)
- **M1:** `classify(.., None)` for the Steam-alone probe. Tested by `steam_in_unix_form_with_no_game_is_steam`. Pass.
- **M2:** the install folder must resolve to `.../steamapps/common/<name>` inside the prefix, and Steam's programs are told by name first. Tests above plus mine. Pass.
- **M3:** `ServerCommandLine` removed. `OurPrefix` keeps a process only on `WINEPREFIX` equality or a Unix program under the prefix by path components, and the Windows form alone never counts. A process of an unknown user is never kept (`keep_user`). Engineer tests for another prefix's Steam and game in Windows form. My `tx2_unix_program_of_a_look_alike_prefix_is_not_ours`: a path that only contains our prefix, and a `prefix-old` sibling, are not ours. Pass.
- **M4:** `launch_game` refuses every `steam:` path before `detect_system`. Engineer test (`steam:570`, `steam:abc`, `steam:`) and my `tx2_bad_steam_like_paths_never_reach_the_runner_or_steam` (also `steam:01`; no slot is taken). Pass.
- **S1:** during Stop only the signalled PIDs are re-read; after Stop one look, then the 2 s cadence (`after_stop_one_look_...`). Pass. Probe cost on a real Mac not measured (G-1 B2 / R-3).
- **S2:** Steam gone for longer than one look during a self-update is not a failed start, and a Steam never seen fails at 10-12 s. Pass.
- **S3** (DEF-03) and **S5** (DEF-04): pass, see section 3.
- **S4:** a start failure's text is in `steam.log` and not in the issue. Pass.
- **S6:** an error after the launch ran is `other`, and the open key is forgotten. Pass. My second-press case confirms that a refused second Play does not forget the waiting game's key.
- **Seam 8:** `steam_sign_in_tick(steam_running)` takes the probe result. "Signed in seen" is set by Ready or by a Play that passed the wait, and cleared when Steam is gone (`a_seen_sign_in_sticks_until_steam_is_gone`). Pass. The slice 1 side (`steam_status` passing it to `derive_state`) is a merge item.
- **Seam 4:** stdout is read in memory and the value never reaches `steam.log` (stub test). stderr goes to the log. A query that never exits is ended at the bound. Pass, except DEF-STEAM3-05. Not wired in `main.rs`.

### 4.2 The real page (built `ui/dist`, mock backend)
- **VST-47c / F-1:** with a W1, W2 or W3 wait on, I pressed Play again on the waited game: tile double-click, Enter on the tile, the Continue card's Resume, and the details "▶ Play" (Library); Play and Enter (Home). The card stayed at the same left, bottom and title, and no toast appeared. All pass. Not checked: the context menu's Play row on the page (it uses the same `play()`, and the store test covers the rule), and the call count on the page (the store test counts calls).
- **VST-47b:** case (4) on the page gives one toast, T14u "Steam is updating Sample Steam Game. Play it when the update has finished.", and no card. Cases (1)-(3) are covered by the store tests (`VST-47b` and `VST-47b in the flow`), as the spec allows. Case (1) depends on slice 1's `settingUp` (SEAM `() => false`), so on a real page T14 cannot appear until slice 1 merges.
- **VST-47d:** store test only, because the mock has one Steam game.
- **VST-49b:** the fade is the `sw-in` keyframe, opacity only, 0.2 s, on Library and Home. With reduced motion it is `none`, 0 s. Pass.
- **VST-52b:** with a log, PF2, PF4 and PF5 show "Log" and the log row. PF2 and PF5 say "may say more"; PF4 does not, by spec. `gameDidNotStart` has no log row. The no-log variants are in the unit test. Pass.
- **r1 criteria re-run:** all hold. VST-34..38, 40, 41, 43..49, 50..54 and 62c pass. VST-42 now passes as restated (`--home-slot`, 532 at 1000x640). The probe's 6 "FAIL" lines are the same selector errors as in r1 (button text read as `t`, the toast matched as the card, `.reveal` taken for a log row, the wrong `closest('div')`), and the direct re-measures pass. VST-39 is measured per state, the same as in r1.

## 5. Not run, and why
- **Gate G-1:**
  - B0/B3: ActiveUser after sign-in, time to Ready, a tray start or self-update gap. S2's 10 s rule is not measured.
  - B2: whether `sysinfo` reads `WINEPREFIX`; the Windows or Unix program form; real `dosdevices`; probe cost.
  - B4: `-applaunch`.
- **Needs a real game or Wine:** R-3 (play time, lock and Stop with a real game); a real `wine reg query` (only stubs were run).
- **Slices 1 and 2:** `open_steam` (F-2), `settingUp` (T14 on the page), slice 1's command builder, and slice 2's source.
- **Other:** pad, screen reader, Windows and Linux builds.

## 6. Recommendations
- Fix DEF-STEAM3-05 before `with_reg_query` is wired: read the output under the same deadline.
- Restate VST-47c's "call count" as a store-test check (as 47b/47d already allow). A page probe cannot count calls on the mock.
