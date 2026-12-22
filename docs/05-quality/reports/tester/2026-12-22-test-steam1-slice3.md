---
id: TEST-STEAM-1-S3-r1
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md (branch feature/STEAM-1-slice3-play, head 61e1e1b, code 6f8e497, red tests e6034eb, base c0e7190);
  spec docs/01-business-analysis/spec/steam.md (REQ-STEAM-15..20, -24, -26, -09); tech design docs/03-design/STEAM-1/tech-design.md (4.2, 4.4, 6.2-6.5, revision 2026-12-22 D4);
  screen spec docs/03-design/STEAM-1/screen-spec.md 2.7-2.9, 7, 9.1 (VST-34..54, 62c, 70) and mockups docs/03-design/STEAM-1/mockup/*.png (main checkout);
  docs/06-governance/process.md ("Which checks to run", PRO-34, PRO-35, Design gate); test plan docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md section 3
links: STEAM-1; DEF-STEAM3-01..04 (this folder); CD-029, CD-030 (merge after slices 1 and 2 and gate G-1)
---
Role: tester

# Test report — STEAM-1 slice 3 (Play through Steam) r1
- Build tested: 61e1e1b (code 6f8e497), as a clean `git archive 61e1e1b` extract in the scratchpad (`steam-tests/out/x-61e1e1b`). Extra cases ran in a second copy (`out/x-61e1e1b-extra`), never in the worktree.
- Date: 2026-12-22. Environment:
  - macOS Darwin 27.2, one machine, Node 23, headless Chrome for the page probes and ui-shots.
  - Own cargo target folders (`steam-tests/target-s1`, `target-s1-tauri`; never `.claude/cargo-target/root` or `target/`, PRO-35/CD-031). `CXXFLAGS=-isystem <sdk>/usr/include/c++/v1`. `npm ci` in the extract.
  - No Wine, no Steam, no real game and no app run.
- Intake (PRO-34): at intake `git status` of the worktree was empty and HEAD was 61e1e1b. During the round the Engineer began r2 work in the worktree: commit ca08c8b (red tests for the design and TA conformance reviews: Steam's folders never the game, the slot freed on a panic, `busy` by cause, ...) plus uncommitted changes to `service.rs`, `service/steam_play.rs` and `steam_play.rs`. That came after intake, so it is not a defect against this handoff, and it is not tested here.

## 1. Verdict: PASS (of 61e1e1b, for what can be tested without a real Steam)
0 blocker, 0 major; 3 minor and 1 trivial defect (DEF-STEAM3-01..04).
- Every scoped check is green, and every Engineer test passes with the handoff's figures.
- I wrote 12 extra Rust cases (8 adapter, 4 core). 7 pass; the other 5 are the evidence for the 4 defects.
- I measured every slice-3 screen criterion on the real page. Each fail the probe reported turned out to be a probe selector error, re-measured directly (section 4.2).

Conditions:
- (a) Merge waits for slices 1 and 2 and for gate G-1 (CD-030). Every Steam command answers "not wired" until slice 1's seams are joined (handoff section 5).
- (b) The r2 work already started in the worktree is new code and needs its own round.
- (c) DEF-STEAM3-01 should be closed before merge. The r2 red commit already names it ("Steam's own folders are never the game"), and so too DEF-STEAM3-04 ("the slot is freed on a panic").

## 2. Figures: run / passed / failed / skipped, by group
Scope (CD-006): `git diff --name-only c0e7190..61e1e1b` touches crates core and library (Rust; `ports.rs` gains `GameProcess::ran_for`, which play and runner implement), `src-tauri/src` (commands, main), `ui/src`, `scripts/*.mjs`, `package.json` and docs (PNGs and engineer reports).

| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` | run: clean (only the third-party `minifb` C warning) |
| `cargo test -p vuretro-core -p vuretro-library` | run: pass. Core 100 (+1 ignored), architecture 4, service 125, library 520 (+13 ignored). Doc-tests 0, none failing. Same as the handoff |
| `cargo test -p vuretro-play -p vuretro-runner` (they implement `GameProcess`) | run: pass, 107 and 72 (+1 ignored). `frontend::env_tests::other_threads_do_not_count_as_nested` passed on the first run, no re-run needed |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | run: clean |
| `cargo test --manifest-path src-tauri/Cargo.toml` | run: 14 pass (2 new: issue kinds' contract names, log path with `~`) |
| `node --test` on the touched UI tests: steamPlay, SteamWaitCard.render, ui-shots.steamplay, quickExit, QuickExitCard.render, launchcard, ui-shots | run: 163 pass, 0 fail |
| `node --test` on the tests next to the touched store and App: baseRetry, pcIcons.wiring, shellNav | run: 31 pass |
| `npm run build` | run: ok |
| ui-shots, slice-3 scenarios: `library:steam-wait:w1/w2/w3`, `home:steam-wait`, `library:steam-failed`, `library:quick-exit:steam-game` (1280x800) | run: 6/6 ok (wait card came 1010 ms after Play) |
| ui-shots regressions of the shared quick-exit card and Home: `library:quick-exit` (+ `:generic`, `:steam`, `:long`, `:esc`, `:x`, `:play`), `home:open` | run: 8/8 ok |
| Page probe `probe-s3.mjs` (selectors adapted to the built markup) + direct re-measures (`s3/fix.mjs`, `s3/kbd.mjs`) | run: see 4.2 |
| PC-QUICKEXIT focus probe (`probe-r2/p4.mjs`) on this build | run: library and Home focus order Show in folder → X, Shift+Tab back, Enter on the reveal keeps the card, Enter on X closes it. Pass |
| Static audit (`static-audit.sh`) + greps for `wineserver`, `ServerKill`, `pkill`, file opens, ActiveUser logging in the new code | run: no finding. The only file opened is `steam.log` (append); no `wineserver -k` on any game path |
| Extra Rust cases (`tx_*`, 12) | run: 7 pass, 5 fail. The 5 fails are the evidence for DEF-STEAM3-01..04; one more first failure was my own mistake (4.1, F1) |
| Not run (CD-006; "test all" not asked): `cargo test --workspace` (settings, controls untouched and not dependents), the whole `npm test`, the other ui-shots scenarios | skipped: out of scope |
| Slice-3 ui-shots at 720x800, 1000x640, Home 1920x1080 as PNGs | skipped as pictures: the same sizes were measured by the probe (VST-35 at 720/300, VST-42/43 at 1920x1080 and 1000x640) |

## 3. New, closed and open defects (by severity)
| ID | Severity | Summary | Status |
|---|---|---|---|
| DEF-STEAM3-01 | minor | When the resolved install folder contains Steam's own folder, Steam's processes count as the game: `classify` checks the folder before the program name, and the folder is not required to be under `steamapps/common`. With `steamapps/common` linked to Steam's folder and `installdir` `bin`, Stop sends SIGTERM to `steamwebhelper`. Traversal, empty and absolute `installdir` are refused, here and in slice 2. Only a link inside the prefix reaches this case, so it is not the plan's blocker case F3. | new |
| DEF-STEAM3-02 | minor | A game in a library on another drive letter inside the prefix (`D:\...`) is never matched, because only `C:` is mapped. Play either times out with "did not start" while the game runs untracked, or is refused (`other`). | new |
| DEF-STEAM3-03 | trivial | A game program whose name starts with `wine` (for example `WineryTycoon.exe`) is taken for a Wine loader, and the game is not seen. | new |
| DEF-STEAM3-04 | minor | A panic in the adapter during Play leaves the playing slot taken until restart. Every later Play is refused and Stop does nothing. The root is the shared `begin`, which predates this slice. | new |

No blocker or major defect. Not counted as defects, by instruction:
- The `busy` wording gap: T14 "Steam is being set up…" is shown for "game updating" and "another game open" too (seen on the page, 4.2).
- The missing `onPreparing`/`onPrepared` import in `ui/src/App.svelte`. It is fixed on this branch and the `main` defect is logged separately.

## 4. Beyond the suite: extra cases, a real run of the game or app
### 4.1 Rust extra cases (fakes of the Engineer's tests; files in the scratchpad extract `x-61e1e1b-extra`)
- Quick-exit boundary through `ran_for`: 14 999 ms and 13 s give a quick exit keyed `steam:570`; 15 000 ms and 17 s give none. Pass (T2).
- A second Steam Play during the wait answers `busy`; `steam_game_open` is true only for that key; Steam's `launch` is asked once. Pass (TA condition, L1).
- Bad keys (`steam:`, `steam:0`, `steam:01`, a trailing space, `/roms/steam:570`, `STEAM:570`) answer `other`, and Steam is never asked. Pass (L6, backend side).
- A PID that stops being the game between SIGTERM and SIGKILL is not killed: only `SIGTERM 200` is sent. Pass (K2).
- With `watch` polling every 100 ms for 20 s, the probe ran at most 10 times. Pass (F5).
- An install folder of `drive_c/Program Files (x86)`, `.../Steam` or a link to `.../Steam` is never accepted and never signals Steam. Pass. Steam is not seen as Steam, so Play ends with `steamDidNotStart`; see DEF-STEAM3-01.
- Steam's UI as the game (link to `Steam/bin`) and `classify(steam.exe)` with the folder above Steam both fail: DEF-STEAM3-01.
- Another drive letter fails (DEF-STEAM3-02); a `wine`-named program fails (DEF-STEAM3-03); the adapter panic fails (DEF-STEAM3-04).
- F1 debounce edges: my first expectation was wrong, so this is not a defect. The end rule is "no sighting for 5 s since the last probe that saw the game". With 2 s probes, a true gap under 4 s never ends a session, a gap of 6 s or more always does, and a gap of 4-6 s may go either way (my 4.5 s gap ended it). That is a ±1 s band around the 5 s debounce, the same probe granularity the TA accepted for `ran_for` (D4). Recorded for the TA as a fact, not a defect.

Judgement on the Engineer's changed expectations:
- 1200 → 1202 s, 30 → 31 s, and the adapter bands (1200..1202, 30..33.2) follow the TA revision D4 exactly: `ran_for` = first unseen − first seen. They stay inside the TD's stated error, |err| < `FOLLOW_PROBE`. They were not loosened to make the code pass.
- `other` → `busy` for an updating game and for a taken slot follows the TA conformance ruling.
- The revision's tests (D4, sign-in watch, `busy`, install folder) were written with their code, not red-first. That is a process deviation, noted for the PM. My extra cases exercise the same rules independently and agree, except DEF-STEAM3-01, which the install-folder test did not cover.

### 4.2 The real page (built `ui/dist`, mock backend; not the Tauri app)
- VST-34: 20/20/350 at 1280x800, expanded and rail. VST-35: 350 at 720x800 and 260 at 300x800. VST-36: padding 12 14, gap 8, title 13/19 600, track 6. All pass.
- VST-37: W2 body 13/19 `--text-2`; W1 and W3 notes 12/17 `--muted`. Pass.
- VST-38: Open Steam then Stop waiting, 28 high, gap 8, right edge at the content's right (355 = 370 − 14 padding − 1 border). Pass, re-measured: the probe had read the box's `t` in place of the text.
- W1 shows only Stop waiting. Pass, re-measured.
- VST-62c: W1, W2 and W3 titles from L1, L2 and L3. Pass.
- VST-39: left 20 and bottom 780 are the same in W1, W2 and W3, each measured on its own. The mock reaches W2 before the 1 s delay, so the live W1→W2 switch was not sampled.
- VST-40: no card on a fast start. Pass, re-measured: the probe had matched the "Started" toast and the Playing banner.
- VST-41: the card appeared 1016 ms after Play (ui-shots: 1010). Pass.
- VST-42 and VST-43: pass at 1920x1080 and 1280x800. At 1000x640 the card is 532 wide, equal to the page's `--home-slot` (532 there). The spec's number "491.2" does not match the slot the existing Home layout computes. Spec figure for the Designer to restate; the card meets the property. No overlap at any size. Bottom = Play top − 24u at all three sizes.
- VST-44: Home fonts 16.8/14/14. VST-45: Play shows `Starting…` and is disabled. VST-46: focus unchanged. VST-48: Esc keeps the card. Role `status`, live `polite`. All pass.
- VST-47: Stop waiting removes the card with no message. Pass.
- VST-49: reduced motion gives no animation and opacity .6. Pass.
- VST-50: on PF1 Open Steam sits 10 below the body, at the same left, 28 high. VST-52: PF1 has no log row (re-measured; the probe had mistaken the `.reveal` class of Open Steam for a log). Both pass.
- VST-51: on the library, the log row is 10 under Open Steam. Pass. On Home both gaps are 8.4 (= 12u); VST-50 states 12u for Home, while VST-51 gives only "10". Note for the Designer.
- VST-54: QXS1 at library and Home, 1280x800 and 1000x640, with none of the forbidden words. Pass.
- Keyboard on the Steam quick exit: Tab order Open Steam → Show in folder → X; Esc closes. Pass.
- VST-70: no raw markers in the wait card.
- Failure mapping for every kind:
  - Cards with a log: steamDidNotStart, noWindow and other show "may say more" and the steam.log row. notReady (PF4) shows Open Steam and the log row, without "may say more".
  - Cards without a log: gameDidNotStart shows Open Steam only; notSignedIn is PF1.
  - Toasts: busy, notSetUp and notInstalled each show their toast (T14, T13, T12).
  - cancelled shows nothing.
  - No raw answer is shown anywhere.
- Look: I compared the real PNGs of the 6 scenarios with the mockups `library-wait-signin`, `home-wait-signin`, `library-failed-signin` and `library-quickexit-steam`. Card anatomy, text, buttons and placement match. Differences come from the mock data: details panel open, the mock game's cover, the title wrapping because the name is longer. One real difference: the Home info line reads "PC (Windows) · Last played just now" where the mockup has "PC (Windows) · Steam · …". That is the source label, slice 2's, not this slice.
- The app itself was not run. Every Steam command answers "not wired" in this build, `open_steam` belongs to slice 1, and there is no Steam to start a game.

## 5. Not run, and why
- Everything that needs Wine, Steam or a real game (gate G-1 and R-1..R-5):
  - B0/B3: `ActiveUser` non-zero after sign-in; time to Ready; behaviour during a tray start or a self-update, where L2 may show while a saved login is restored.
  - B2: whether `sysinfo` shows `WINEPREFIX` and which program path form a Wine process exposes on macOS, which decides between `EnvPrefix` and `ServerCommandLine`. In this build the environment read was compiled, not run against a Wine process.
  - B4: `-applaunch` to a running and to a starting Steam; whether the game shows up under its install folder.
  - CPU budgets; the overlay; SteamStub games; R-3 (5 min ≈ 5 min, lock, Stop leaves Steam running).
- The joined seams: slice 1's command builder, `open_steam`, the sign-in watch calls in `setup_steam`/`steam_tick`, and slice 2's source and `busy` in uninstall. They are tested only against fakes here.
- Pad, screen reader and other OSes (Windows and Linux builds) were not run.

## 6. Traceability
| REQ | Covered by | Result |
|---|---|---|
| 15 Play once, start Steam, sign-in wait, limits | Eng wait_and_launch tests (each limit, L1-L3 once, Stop → cancelled); VST-34..49, 62c | pass (fakes) |
| 16 play time is the game's own | Eng "Steam alone adds none"; D4 tests; tx quick-exit boundary | pass |
| 17 lock from Play to end | Eng lock tests; tx second Play during the wait | pass; panic path DEF-STEAM3-04 |
| 18 follow the game, not the launcher | Eng follow tests; tx probe rate, debounce edges | pass; DEF-STEAM3-02, -03 |
| 19 Stop ends only the game, no `wineserver -k` | Eng Stop test; tx K2; static audit | pass; DEF-STEAM3-01 (Steam's UI when the folder contains it) |
| 20 quick exit, Steam wording | Eng 4 s quick exit; tx 14.999/15.000 s; VST-50/51/54; QX regressions | pass |
| 24 play failures | steamPlay.test; page mapping of every kind (4.2) | pass; `busy` wording gap for the Designer |
| 09 Ready via `reg query`, value dropped | Eng parser and leak test (sentinel `0x00bc614e` in no line, note or call); static audit | pass |
| 26 a game running at quit ends with Steam | slice 1's quit hook | not in this slice (slice 1) |

## 7. Residual risks and recommendations
- Fix DEF-STEAM3-01 before merge: classify Steam's programs by name first, and require the resolved folder to sit under `steamapps/common`. The r2 red commit ca08c8b already targets it.
- If G-1 B2 forces `ServerCommandLine`: in that mode every process of the user is classified by command line, so a same-named game in another Wine prefix (Porting Kit, CrossOver) would count as ours and be signalled by Stop. The code says so. The TA should re-check before switching (the r2 red commit names "other prefixes are never ours").
- A Steam quick exit appends its line to `native.log` and reads that log's tail for a Steam-client marker. The line can then say "could not reach the Steam client" for a game Steam started, and the card's log row points at the log of the last Windows game run outside Steam. For the BA with the open point D6 / screen spec 12.3.
- For the Designer:
  - `busy` strings for "updating in Steam" and "another game is open".
  - VST-42's 1000x640 width figure.
  - VST-51 on Home.
- Process note for the PM: the revision tests were written with their code (4.1).
