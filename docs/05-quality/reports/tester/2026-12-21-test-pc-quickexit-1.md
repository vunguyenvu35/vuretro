---
id: TEST-PC-QUICKEXIT-1-r1
status: draft
date: 2026-12-21
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-21-handoff-pc-quickexit-1.md (branch defect/PC-QUICKEXIT-1-quick-exit-message);
  spec docs/01-business-analysis/spec/pc-quickexit.md (rev 2); tech design docs/03-design/PC-QUICKEXIT-1/tech-design.md; ADR-007;
  screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md (VQ-1..46); docs/06-governance/process.md ("Which checks to run", PRO-32, PRO-34)
links: PC-QUICKEXIT-1; r2 section below (90dee83, PASS); DEF-QEXIT-01 (2026-12-21-DEF-QEXIT-01-toast-covers-card.md); DEF-QEXIT-02 (2026-12-21-DEF-QEXIT-02-tab-order.md)
---
Role: tester

# Test report — PC-QUICKEXIT-1 r1
- Build tested (commit): 70639ca (stated head; code head d628d3f; `git diff d628d3f 70639ca` = the handoff report only), tested as a clean `git archive 70639ca` extract in the session scratchpad (`node_modules` symlinked there; the repo untouched). Worktree `git status`: clean; HEAD = 70639caadf61905c5f6864abe155ab243d6cbdb4 (PRO-34 intake OK).
- Date: 2026-12-21   Environment: macOS (Apple silicon), one machine; headless Google Chrome through the CDP for the page; shared cargo targets of PRO-32.

## 1. Verdict: FAIL
Every automated check is green and every REQ-QEXIT criterion holds, but one measurable design case fails: off Home a toast lies on the bottom of the card instead of 10 px above it (VQ-13, DEF-QEXIT-01, minor), and the card's Tab order is the reverse of the screen spec (DEF-QEXIT-02, trivial). process.md step 4 needs all cases green for a PASS. No blocker or major defect; both fixes are small UI changes.

## 2. Figures
Scope from `git diff --name-only main...70639ca` (52 files): `crates/core/src/{lib,ports,quickexit,service}.rs`, `crates/core/tests/service.rs`, `crates/library/src/adapters/launcher.rs`, `src-tauri/src/commands/launch.rs`, `ui/src/{App.svelte,components/QuickExitCard*.{svelte,js},lib/{api,mock,quickExit*,store.svelte}.js}`, `package.json`, `scripts/ui-shots*.mjs`, docs and 30 PNGs. Rows of the decision table: `crates/**/*.rs`, `src-tauri/src/**`, `ui/src/**` + `package*.json`, `scripts/*.mjs`, docs.

Scoped checks, all on the extract:
- `cargo fmt --all --check` (root): run, clean.
- `cargo fmt --check` (src-tauri): run, clean.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: run, 883 passed, 0 failed, 15 ignored (pre-existing ignores plus the timing test). The 16 `quickexit::tests`, the 7 new service tests and `launcher::the_exit_code_is_kept_and_a_killed_process_has_none` named and green.
- src-tauri `cargo clippy --all-targets -- -D warnings`: run, clean (this also is the `cargo check` src-tauri the `crates/**` row asks for).
- src-tauri `cargo test`: run, 12 passed, 0 failed (the 5 new `commands::launch::tests` payload tests among them).
- `node --test` on the 14 files that cover the touched UI files (the two new ones plus every test that reads `store.svelte.js`, `App.svelte`, `api.js`, `mock.js`, found by grep, plus `scripts/ui-shots.test.mjs` for the `scripts/*.mjs` row): run, 238 passed, 0 failed.
- `npm run build`: run, built, no warnings.
- ui-shots, the 10 new scenarios at 1280x800, 1000x640, 720x800: run, 30/30 ok (output to the scratchpad; `real/library-quick-exit.png` byte-identical to mine, Home differs only in the clock).
- ui-shots `library:quick-exit` and `:long` at 400x800 and 300x800 (VQ-3): run, 4/4 ok (360 and 260 px wide).
- Timing test (`timing_of_the_check_on_a_large_fixture`, ignored by default): run, best of 5 = 4.9 ms debug build (budget 20 ms).
- Tester probe (own CDP script in the scratchpad, not committed) on the real page for VQ-4..14, 17, 19..25, 27, 29..33, 39..42, 44, 46: run, results in section 4; VQ-13 fails.
- Tester extra Rust cases (scratch files in the extract only): run, 9 passed (section 4).
- Not run (scoped, CD-006): the rest of the workspace tests, the whole `npm test`, other ui-shots scenarios; the full suite was not asked for ("test all").

## 3. Defects
| ID | Severity | Status | Summary |
|---|---|---|---|
| DEF-QEXIT-01 | minor | new | Off Home a toast covers the card's last 60 px (log path, part of the log row) instead of stacking 10 px above (VQ-13 fails; VQ-14 holds). Likely in the main case: the 9 s "No gamepad" and 4.2 s "Started" toasts of Play are still up when a 4-5 s game quits |
| DEF-QEXIT-02 | trivial | new | Tab reaches the X before "Show in folder"; screen spec 5 says "Show in folder", then X |

Closed: none (first round). Blocker/major: 0.

## 4. Beyond the suite
Real page (headless Chrome, `ui/dist`, mock backend), measured:
- VQ-1/2/3: 20/20 from the corner; 380 at 1280 and 720, 360 at 400, 260 at 300. VQ-4: card box identical with the sidebar expanded (224 px) and the rail (64 px).
- VQ-5: radius 12 px, border 1 px rgb(28,33,48) = `--border`, background rgb(15,18,26) = `--surface` opaque, backdrop none. VQ-6: 15 / 13. VQ-7: 13, X 24x24. VQ-8: title, body, log row and path all at x 937 = chip right + 12. VQ-9: all at 1247 = X right. VQ-10: gaps 6 / 10 / 4 / 15. VQ-11: 13/19/600, 13/19/400, 12/17/400, 12/17 JetBrains Mono, button 12/500. VQ-12: button 28 high, centre = label centre (713).
- VQ-13: FAIL (DEF-QEXIT-01): toast bottom 780 = card bottom; wanted card top - 10 = 554. VQ-14: same left/right edges (880/1260): pass.
- VQ-15/16: Home 1920x1080 left 96, bottom 874 = Play top - 24u, width 760; 1280x800 64 / 653.61 (want 653.62) / 532; 1000x640 50 / 501.61 / 491.2. VQ-17: right edge 856 <= 1240; 596 <= 807.2; 541.19 <= 541.2. VQ-18 (ui-shots judge): no overlap. VQ-19: 1000x640 long title top 254.8 >= 249.7. VQ-20: 1280x800 top 459.1 > caption bottom 322.8. VQ-21: 640x400 (u 0.5) top 180.5 >= 175.5, `overflow-y: auto`, scrollHeight 174 > clientHeight 123. VQ-22: 16.8/14/14/14/14 px at u 0.7. VQ-23: 16.8 and 11.2 at u 0.7 (24 and 16 at u 1). VQ-24: 28/28 at u 0.7, 40/40 at u 1.
- VQ-25: on Home with a toast up the card is `visibility: hidden` with its box kept; after the toast it is visible, box unchanged: pass.
- VQ-26/27: no sideways scroll; widest descendant right edge = content-box right (1247) also with the long fixture. VQ-28: component test. VQ-29: from the computed colours: 15.56, 11.40, 6.09, 10.51 (all at the spec's values).
- VQ-30: button hover fill `--text` at 0.16. VQ-31: X hover fill 0.08, colour `--text`. VQ-32: button 2 px solid accent offset 2; X 2 px solid accent offset 1. VQ-33: Home ring 2.1 px `--bg` then 3 px accent (max(2,3u), max(3,4u) at u 0.7).
- VQ-34/35: ui-shots judge (focus not in the card; status/polite/Dismiss) and render tests. VQ-36: ui-shots `play` variant (card gone before the banner). VQ-37: unit test (second payload replaces; one mount in App.svelte by construction); not on the real page (the mock sends one payload). VQ-38: ui-shots `esc` variants on Library and Home (D-5 = A: first Esc closes only the card, second goes to the Library); extra: Esc with focus inside the card closes it and stays on the view. VQ-39: still shown after 30.5 s. VQ-40: animation 0.2 s ease-out, opacity keyframe only (source). VQ-41: with reduced motion `animation-name: none`. VQ-42: texts on the page exactly QX1 + QX3 / QX2 / QX4 + QX5 + path + QX7; QX1b, QX2b, QX2c, QX3b by unit tests. VQ-43: unit, render and ui-shots checks. VQ-44: click on "Show in folder" leaves the card; one `reveal(log)` call by the App.svelte wiring test (the mock's `reveal_path` is a no-op, not counted on the page). VQ-45: unit test (`baseNotice` cleared). VQ-46: Play enabled and `elementFromPoint` at its centre is Play at 640x400, 1000x640, 1280x800, 1920x1080.
- Design gate: real screenshots `real/library-quick-exit.png` and `real/home-quick-exit.png` compared with `mockup/library-onlinefix.png` and `mockup/home.png`: same placement, sizes, colours and text; the only differences are the title (the mock's Windows game is "Mega Man X8", one line, so the corner card is 216 vs 229 px), as the Engineer's "Known differences" says. The 1000x640 Home `long` fixture (three files, 109-character path) reaches the limit line and scrolls inside, cutting the path in the picture; allowed by 3.2, and beyond the backend's real content (at most 2 names today).

Extra cases (Rust, scratch only): a symlink named `OnlineFix.dll` counts as a name (no file opened); near names (`OnlineFix.dll ` with a space, `OnlineFix.dll.bak`, `OnlineFix`, Cyrillic look-alike, `OnlineFix64.dll`, `OnlineFix.url`) are not a cause; 14 999 999 999 ns quick, 15 000 000 000 ns not; the line for 14.999 s says "14 s", a negative code prints as is, no newline inside the line; a marker in a non-UTF-8 log is found, one straddling the 2 MiB boundary is not (accepted bound); appending to a log path that is a folder errors without a panic; 4 100 entries are cut to 4 096; through the service, a quick exit with an unwritable log still gives the message (cause OnlineFix) and frees the place; two quick exits in a row each add one line. A non-UTF-8 file name could not be made on APFS (case not applicable here).

Read, not run: `App::watch` sets `stopped` when it consumes a stop and once more after the loop; the run time is from `begin`'s `started` (after spawn) to the poll that saw the end; the check runs before `finish`; `game-exited` is emitted once per watcher thread (unchanged); play time is `finish()` unchanged; nothing is stored (quitting the app leaves nothing for the next start).

## 5. Not run, and why
- The app, Wine and any game (BBTAG by Play, modes B/C, a real `native.log`): not run on instruction; the real end-to-end case is unverified.
- The real reveal in Finder, a real pad's B, a screen reader: not available headless; pad B only as the Escape key it is sent as.
- Linux and Windows (`logShown` without `~`, "exit status" wording): not run, only one Mac; covered by `cfg` branches and unit tests here.
- VQ-37 and VQ-45 on the real page: the mock sends one payload and no BASE-RETRY notice; covered by unit tests only.

## 6. Traceability
| Requirement | Verified by | Result |
|---|---|---|
| REQ-01 T = 15 s strict, fixed | `a_run_under_fifteen_seconds_is_quick_at_millisecond_precision` (14 999 / 15 000 ms), extra ns case; `QUICK_EXIT` const, no setting/env/UI (grep) | pass |
| REQ-02 a stop is never quick | `a_run_the_person_ended_is_never_quick`, service `a_game_the_person_stopped_is_not_a_quick_exit…`; app quit: nothing stored (read) | pass |
| REQ-03 status recorded only; code() vs SIGKILL | `the_exit_status_takes_no_part…`; `launcher::the_exit_code_is_kept_and_a_killed_process_has_none` (exit 9 = Some(9), killed = None) | pass |
| REQ-04 exact names, case-insensitive, one folder, no file opened | fixture tests (dll, ini, case, both, sub-folder, url, 64, proxy, dir, missing folder) + extras; code: `read_dir` + `file_type` only | pass |
| REQ-05 marker in own log, optional, OnlineFix wins | marker, mvk-only, files+marker, 2 MiB bound tests | pass |
| REQ-06 hand-off bounded | no change (read) | pass |
| REQ-07 message, QX4 has no "emulator"/"release" | `QX4…` unit test; page text measured | pass |
| REQ-08 log path + "next launch replaces it" + reveal | payload test (`log`, `logShown` with `~`); QX5; wiring test | pass |
| REQ-09 log line text | exact text test for the three causes and `None`; service tests (last line) | pass |
| REQ-10 no raw lines / exit code in payload or card | `no_raw_line_of_the_log_reaches_the_page`, VQ-43 tests | pass |
| REQ-11 information only, Play usable, dismissable | VQ-46, VQ-38, X, launch clears | pass |
| REQ-12 no URL/site/group | strings and TROUBLESHOOTING grep: none | pass |
| REQ-13 only PC games | console and native service tests | pass |
| REQ-14 grace failures unchanged | `a_windows_game_that_fails_while_it_starts…` | pass |
| REQ-15 payload per ADR-007, once, play time/lock unchanged | `{"quickExit":null}` and BBTAG JSON tests; service tests (meta, place free) | pass |
| REQ-16 user guide | TROUBLESHOOTING section 3 and section 2 line (read) | pass |
| REQ-17 time only | code: no window/Accessibility check (read) | pass |
| Screen spec VQ-1..46 | section 4 | VQ-13 fail; Tab order (section 5) fail; rest pass or covered as stated |

## 7. Residual risks and recommendations
- Deviations judged: (1) the append error is ignored without `log::warn!` because `vuretro-core` has no `log` dependency (confirmed in its Cargo.toml): acceptable, no user-visible effect, and my extra test shows the message still comes; an `eprintln!` would need no dependency if the TA wants a trace. (2) `onGameExited` uses the mock listener outside Tauri: inside Tauri the call is unchanged; follows the `onPcArchiveProgress` precedent and INTERFACE-SPEC 8; acceptable. (3) Poll `Err` ends with no check; `program_dir` falls back to the exe's folder (the folder `spawn_native` uses); a non-quick `game-exited` keeps a shown card; a non-number `runSecs` drops the run sentence: all consistent with the spec and screen spec 2.2 / 6 (the body is never empty). (4) `FakeProcess::stop` now ends as a SIGKILL (`success: false, code: None`): the only removed line in the old tests; no expected value changed. The TA's conformance review is separate.
- The app's own SteamClient line contains `[S_API FAIL]`; harmless today because every launch recreates `native.log`, but any future path that appends without recreating would re-match it.
- The TROUBLESHOOTING entry says the next launch "of any Windows game" replaces the log; native macOS programs also use `spawn_native` and the same file (wording only).
- Re-test after the fix: DEF-QEXIT-01 with a toast scenario (VQ-13/14) and DEF-QEXIT-02, plus the scoped UI checks and the 10 ui-shots scenarios.

---

# Test report — PC-QUICKEXIT-1 r2
- Build tested (commit): 90dee83 (stated head of the round 2 handoff, branch `defect/PC-QUICKEXIT-1-quick-exit-message`), tested as a clean `git archive 90dee83` extract in the session scratchpad (`node_modules` symlinked there; the repo untouched). Worktree `.claude/worktrees/eng-quickexit`: `git status` clean, HEAD 90dee83 (PRO-34 intake OK).
- Date: 2026-12-21   Environment: macOS (Apple silicon), one machine; headless Google Chrome through the CDP, built `ui/dist` with the mock backend.
- Inputs read: the handoff's round 2 sections, the Designer's "Round 2 ruling" (option a), the r1 report and DEF-QEXIT-01/02, the whole diff `70639ca..90dee83`.

## R2.1 Verdict: PASS
Both r1 defects are fixed and re-verified on the real page with my own probe; every r2 check is green; the r1 Rust and payload behaviour is untouched (no Rust, `src-tauri` or `ui/src/lib` file in the diff). 0 blocker/major defects, no open defect, no r2 case left unrun. What could not be run is listed in R2.5 (same limits as r1: no app, Wine or game on instruction).

## R2.2 Scope and checks
`git diff --name-only 70639ca..90dee83` (11 files): `ui/src/components/{QuickExitCard.svelte,Toasts.svelte,QuickExitCard.render.test.js}`, `scripts/{ui-shots.lib.mjs,ui-shots.quickexit.mjs,ui-shots.test.mjs}`, `docs/09-user-guide/TROUBLESHOOTING.md`, the handoff and 3 new `real/**/library-quick-exit-toast.png`. Rows of the decision table: `ui/src/**`, `scripts/*.mjs`, docs. `git diff --stat 70639ca..90dee83 -- crates src-tauri ui/src/lib Cargo.toml Cargo.lock package.json package-lock.json`: empty.

- `cargo fmt` / clippy / tests (root and src-tauri): skipped, reason: the r2 diff changes no Rust, `src-tauri`, Cargo or package file (checked above); round 1 ran the full scoped Rust checks on 70639ca, green (R1 section 2).
- `node --test` on the tests that cover the touched files: `QuickExitCard.render.test.js`, `ui/src/lib/quickExit.test.js`, `scripts/ui-shots.test.mjs`: run, 129 passed, 0 failed (includes the new Tab-order, X-cell, `--qx-lift` and toast-judge tests). Tests that read toasts (`homeLayout`, `baseRetry`, `updateNotice`, `scripts/docs-restructure`, found by grep for `Toasts|toast|onhome`): run, 64 passed, 0 failed.
- `npm run build`: run, built, no warnings.
- ui-shots, the 11 PC-QUICKEXIT scenarios (the 10 of r1 + `library:quick-exit:toast`) at 1280x800, 1000x640, 720x800: run, 33/33 ok (the judge now also checks the X's box in row 1, column 3).
- ui-shots `library:quick-exit`, `:long`, `:toast` at 400x800 and 300x800 (VQ-3 and the toast at narrow widths): run, 6/6 ok (toast gap 10.0 px, same edges at 360 and 260 px wide).
- Screenshot comparison with r1 / the committed `real/` shots (byte compare): run. All Library shots that have no timed element are byte-identical to r1 (`library-quick-exit`, `-generic`, `-steam`, `-long`, `-esc`, `-x` at the 3 sizes; `-play` at 1280 and 1000); `home-quick-exit-esc` identical at 3 sizes. Differences, looked at: `library-quick-exit-toast` (toast countdown bar length only) and `720x800/library-quick-exit-play` ("Started" toast countdown bar only), Home `quick-exit`/`-long` (the Home clock, as in r1). Look against screen spec 2.3 / the library-states mockup: the toast sits in the card's 380 px column 10 px above it, the card fully visible.
- Tester probe (own CDP scripts in the scratchpad, not committed) on the r1 build (70639ca) and the r2 build: run, results in R2.3.
- `home:update-toast` (out of scope, Engineer's note): run on a clean `git archive main` (31bbb2c) and on 90dee83: FAIL on both, "timed out waiting for the toast on library". Pre-existing on `main`, not caused by this item; for the PM to log in the backlog.
- Not run (scoped, CD-006): the rest of `npm test`, the other ui-shots scenarios, the workspace tests; "test all" was not asked.

## R2.3 Results
- DEF-QEXIT-01 / VQ-13 / VQ-14 (toast over the card, off Home, Cores & BIOS > Check for updates): one toast: 1280x800 toast 880..1260, bottom 554, card top 564: gap 10.0, same edges; 1000x640 with the long card (320 px): toast bottom 290, card top 300, gap 10.0; 720x800: gap 10.0, edges 320..700 = card. Two toasts (second "Check for updates"): the lowest still 10.0 px above the card, the second 10 px above the first (424..484 / 160..220), no toast overlaps the card, `elementFromPoint` at the centre of "Show in folder" and of the log path hits the card at all 3 sizes. After the X: the card goes, `--qx-lift` is removed and the stack returns to bottom 20 px (lowest toast bottom 780 of 800, 620 of 640). Pass.
- VQ-25 (Home): toast raised off Home, then "Home screen": the stack has class `onhome`, `bottom: 146.4px` (the Home rule, not lifted), `--qx-lift` empty, the toast in the banner slot (64..596, bottom 653.61) and the card `visibility: hidden`; after the toast ends the card is visible again at the same box (64, 459.06, 532 x 194.55). Unchanged from r1. Pass.
- DEF-QEXIT-02 / screen spec 5 (real Tab presses via CDP `Input.dispatchKeyEvent`, 1280x800): Library: Tab 40 = "Show in folder", Tab 41 = X, next Tab leaves the card; Home: Tab 3 = "Show in folder", Tab 4 = X. Shift+Tab from the X returns to "Show in folder" (both views). Enter (with the key's text) on "Show in folder" keeps the card; Enter on the X closes it (both views). The same probe on the r1 build reproduces the defect (no X after "Show in folder"), so the probe discriminates. Pass.
- X box unchanged vs r1: measured with the same probe on both builds for onlinefix / steam / unknown / long, Library and Home, at 1280x800, 1000x640, 720x800 (24 cases): card and X boxes identical in all 24 (Library X 24 x 24 at 13 px from the card's right, 16 px below its top; Home 28 x 28 at u 0.7, 20 x 20 at u 0.5). Computed `grid-row/grid-column` of the X = 1 / 3; the X is the card's last child. Pass.
- VQ-42 per the ruling: the render test strings equal the four values of the Designer's ruling word for word (diff read); on the real page the card's text is "… closed right after it started OnlineFix files were found … Log (the next launch replaces it) Show in folder ~/Library/Application Support/dev.vuvn.vuretro/logs/native.log ✕" (✕ last) on Library and Home. Pass.
- VQ-35 unchanged: `role="status"`, `aria-live="polite"`, `aria-labelledby` points at the title ("Mega Man X8 closed right after it started"), the X's `aria-label="Dismiss"` on the real page; the r1 render test passes unchanged. Pass.
- TROUBLESHOOTING wording (r1 residual note): now "The next Windows game or native macOS program you start replaces that file"; matches `spawn_native` writing the same `native.log`. Closed.

## R2.4 Defects
| ID | Severity | Status after r2 |
|---|---|---|
| DEF-QEXIT-01 toast covers card | minor | closed (verified r2 on 90dee83) |
| DEF-QEXIT-02 tab order | trivial | closed (verified r2 on 90dee83, Designer ruling a) |
New defects in r2: none. Out of scope, for the PM: ui-shots `home:update-toast` times out on `main` 31bbb2c (pre-existing).

## R2.5 Not run or not verified, and why
- The app in a real Tauri window, Wine and any game (BBTAG by Play, a real `native.log`): not run on instruction; the end-to-end case stays unverified, as in r1.
- A screen reader (VoiceOver) announcement order: not run; the order is verified as DOM order, the accessible name and real Tab presses only.
- Real reveal in Finder, a real pad: not available headless.
- Linux and Windows: not run, one Mac only.
- Many toasts (3+) over a tall card in the minimum window (1000x640): not measured; with the long card two toasts end at top 160, so roughly four more would leave the top of the window. This is the generic stack behaviour, not a spec criterion; a residual risk only.
- Rust checks: skipped in r2 for the reason in R2.2 (no Rust change; r1 green on 70639ca).
