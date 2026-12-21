---
id: HANDOFF-PC-QUICKEXIT-1-r2
status: draft
date: 2026-12-21
author-role: engineer
sources: docs/01-business-analysis/spec/pc-quickexit.md (rev. 2); docs/03-design/PC-QUICKEXIT-1/tech-design.md; docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md; docs/03-design/PC-QUICKEXIT-1/screen-spec.md; docs/08-implementation/reports/engineer/2026-12-21-plan-PC-QUICKEXIT-1.md
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; CD-026; TEST-PC-QUICKEXIT-1-r1; DEF-QEXIT-01; DEF-QEXIT-02
---
Role: engineer

# Handoff — PC-QUICKEXIT-1 r1
- Branch: `defect/PC-QUICKEXIT-1-quick-exit-message` (worktree `.claude/worktrees/eng-quickexit`). Commits: `be2f6ab` tests first (red), `d628d3f` code (the code head), then one commit that adds only this report (its hash is in the hand-back; `git diff d628d3f HEAD --name-only` lists only this file).   Environment run on: macOS, Apple M5 Pro, one machine.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped tests run on a clean `git archive d628d3f` extract (scratch folder, `node_modules` linked): all green (numbers in section 3).

## 1. Done (by requirement/task)
- REQ-QEXIT-01/-02/-03/-17: `crates/core/src/quickexit.rs` `is_quick` (`run < 15 s`, never when stopped; no status, no window); `App::watch` keeps a local `stopped` flag and the exit code, returns `Ended { quick_exit }`; `App::with_quick_exit_after` for tests.
- REQ-QEXIT-04/-05: `list_names` (one `read_dir`, folders and non-UTF-8 names skipped, at most 4 096 entries), `cause` (`OnlineFix.dll`/`OnlineFix.ini`, ASCII case-insensitive, sorted, at most 4; else `[S_API FAIL]` in the last 2 MiB of `native.log`; else unknown).
- REQ-QEXIT-09: the `[vuretro] …` line of tech design 5 appended to `native.log` before `finish()`; it starts on its own line even when Wine's output did not end one.
- Section 6: `ports::Exit.code` from `ExitStatus::code()` in `Runner::poll`.
- ADR-007 / REQ-QEXIT-08/-10/-15: `launch.rs` `Exited` payload `{quickExit: null | {game, runSecs, cause, files, log, logShown}}`, `logShown` with `~` (not on Windows).
- REQ-QEXIT-07/-11/-12/-13/-14 and the screen spec: `ui/src/lib/quickExit.js` (QX1..QX8, one card, cleared on any launch, Esc/B rule D-5 = A), `ui/src/components/QuickExitCard.svelte` (3.1 corner, 3.2 Home slot with the frame limit, `role=status`, no focus taken, fade 200 ms / none with reduced motion, hidden under a Home toast), `App.svelte` listener reads `payload?.quickExit` and closes the BASE-RETRY notice, `store.svelte.js` (`app.quickExit`; `play`, `playNative`, `runDemo` clear it first; `escapeBack` closes it first), `api.js` doc comment, `mock.js` `#quickexit=onlinefix|steam|unknown|long`.
- ui-shots: scenarios `library:quick-exit[:generic|:steam|:long|:esc|:x|:play]`, `home:quick-exit[:long|:esc]` with a judge (VQ-1..3, 15, 16, 18, 19, 26, 34, 35, 36, 38, 43, 46). Screenshots: `docs/03-design/PC-QUICKEXIT-1/real/*.png` (1280x800), `real/1000x640/`, `real/720x800/` (30 files).
- REQ-QEXIT-16: `docs/09-user-guide/TROUBLESHOOTING.md` section 3 "A Windows game closes right after it starts", and the `native.log` line in section 2.
- Timing (tech design 7, measured once, not asserted): check after a quick exit on 2 000 entries and a 2 MiB log, best of 5: **5.0 ms debug build, 1.3 ms release** (Apple M5 Pro). A first version took 28.7 ms in a debug build (byte-window search); it now uses std's substring search.

## 2. How to build, run and check (copy-pasteable commands)
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-quickexit
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/tauri CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/tauri CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo test --manifest-path src-tauri/Cargo.toml
# timing (prints, not asserted)
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo test -p vuretro-core --lib timing_of_the_check -- --ignored --nocapture
# UI (worktree needs node_modules: ln -s /Users/vunguyenvu/Projects/myapp/vuretro/node_modules node_modules)
node --test ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js ui/src/lib/baseRetry.test.js ui/src/lib/gameMenu.library.test.js ui/src/lib/homeLayout.test.js ui/src/lib/launchcard.test.js ui/src/lib/pcIcons.test.js ui/src/lib/pcIcons.wiring.test.js ui/src/lib/pcwizard.render.test.js ui/src/lib/shellNav.test.js ui/src/components/home/Shelf.render.test.js ui/src/components/home/SystemFilter.render.test.js ui/src/components/home/Tile.render.test.js scripts/ui-shots.test.mjs
npm run build
for s in 1280x800 1000x640 720x800; do o=docs/03-design/PC-QUICKEXIT-1/real; [ $s != 1280x800 ] && o=$o/$s; node scripts/ui-shots.mjs --item PC-QUICKEXIT-1 --size $s --out $o library:quick-exit library:quick-exit:generic library:quick-exit:steam library:quick-exit:long library:quick-exit:esc library:quick-exit:x library:quick-exit:play home:quick-exit home:quick-exit:long home:quick-exit:esc; done
```

## 3. Self-check results: tests, fmt, clippy — not a PASS confirmation
Same results in the worktree and on the clean extract of `d628d3f`:
- `cargo fmt --all --check`, `src-tauri cargo fmt --check`: run, clean.
- clippy `-D warnings`, `vuretro-core`, `vuretro-library`, `vuretro-play`, `vuretro-runner`, all targets: run, clean. src-tauri clippy all targets: run, clean.
- `cargo test` of those four crates: run, 883 passed, 0 failed (15 ignored, among them the timing test). src-tauri tests: run, 12 passed.
- UI: 14 test files listed above (the new ones and every test that reads a touched file): run, 238 passed, 0 failed. `npm run build`: run, built, no warnings.
- ui-shots, the 10 new scenarios at 1280x800, 1000x640, 720x800: run, 30/30 ok. Other ui-shots scenarios: not run (scoped, CD-006).
- Full suites (workspace tests, whole `npm test`, all ui-shots): not run (only on "test all").

## 4. Spec gaps, contradictions, deviations (expected values not changed)
- Deviation 1 (tech design 5): an append error is ignored silently instead of `log::warn!`, because `vuretro-core` has no `log` dependency and adding one is a dependency change (escalation). Behaviour kept: the message is still shown. The TA/PM may want the warning; it needs a dependency decision.
- Deviation 2 (tech design 1 "api.js code unchanged"): `onGameExited` now uses a mock listener outside Tauri (as `onPcArchiveProgress` does) so `mock.js` can send the payload (INTERFACE-SPEC 8). Inside Tauri the call is unchanged.
- Interpretations (design silent): a poll error (`Err`) ends the watch without a quick-exit check; `Running.program_dir` falls back to the program's folder when `NativeSpec::cwd` is `None` (the same folder `spawn_native` starts it in); a `game-exited` without a quick exit keeps a card already shown (the card only goes by X, Esc/B, a launch or a new quick exit, screen spec 2.2); a `runSecs` that is not a number drops the run sentence instead of inventing words.
- The test fake `FakeProcess::stop` now ends with `success: false, code: None` (as the real SIGKILL), and the fakes carry `code`; no expected value of an existing test changed.
- INTERFACE-SPEC 2.4 still says "as built: `()`" for `game-exited`: the TA's document, to update after the merge.
- Screen spec 11 "Known differences" (Designer): real heights differ from the mockup because the mock's Windows game title fits one line (corner card 216 px vs 229; generic 178 = 178; Home 1280x800 532 x 194.5 at 459.1 = spec). The `long` fixture (95-character title, three files, 109-character path) is longer than the mockup's; at Home 1000x640 it reaches the frame limit line (top 254.8) and scrolls inside, as 3.2 allows.

## 5. Not done, known limitations, not verified (what was not run, on which OS), risks
- No Wine, no game, no app run: BBTAG by Play on the Mac (the real end-to-end case), the mode B/C behaviour, and the real `native.log` contents are not verified. Only on one Mac; Linux and Windows not run (the `logShown` and "exit status" Windows branches are covered by `cfg` only).
- Not measured on the real page: toast stacking VQ-13/14 and the Home toast hiding VQ-25 (only the class is tested), hover and focus styles VQ-30..33, contrast VQ-29, motion VQ-40/41 (source only), 1920x1080 and 640x400 Home (VQ-15/16 at those sizes, VQ-21), 400 and 300 px windows (VQ-3), VQ-4 rail vs expanded. "Show in folder" calls `api.reveal(log)` (wiring test); the reveal itself (Finder) not run. Pad B is tested as the Escape key it is sent as; no real pad, no screen reader.
- Out-of-scope findings for the PM: none new beyond PC-HANDOFF-1, QEXIT-GRACE-1, HOME-SLOT-NOTICE-1 (already logged).

## 6. Fix round: defects fixed and how to re-check them
### Round 2 (after TEST-PC-QUICKEXIT-1-r1 FAIL)
- Commits: `c799555` tests first (red: 2 render tests; ui-shots `library:quick-exit:toast` FAIL "the lowest toast's bottom is -216.0 px above the card's top (wanted 10, VQ-13)"), `95632fd` fix (the code head), then one commit that adds only this section (its hash is in the hand-back).
- DEF-QEXIT-01 (fixed): `QuickExitCard.svelte` binds its border-box height and, only off Home while shown, sets `--qx-lift` = height + 10 px on `<html>` (removed on Home, when the card goes and on unmount); `Toasts.svelte` `.stack` bottom is `calc(20px + var(--qx-lift, 0px))`; the `.stack.onhome` rule keeps its own bottom, so VQ-25 (card hidden under a Home toast) is unchanged. New ui-shots variant `library:quick-exit:toast` (opens Cores & BIOS, presses "Check for updates", judges VQ-13/VQ-14 with `quickExitToastProblems`): 1280x800 toast 880..1260, bottom 554.0, card top 564.0, gap 10.0 px; 1000x640 gap 10.0; 720x800 gap 10.0, same edges at all three. Screenshots: `docs/03-design/PC-QUICKEXIT-1/real/library-quick-exit-toast.png`, `real/1000x640/`, `real/720x800/`.
- DEF-QEXIT-02 (NOT fixed, blocked): moving the X after the path in the DOM (grid cell kept with `grid-row: 1; grid-column: 3`) gives the spec's Tab order and the same pixels (tried: library and Home screenshots identical apart from the clock), but it moves the "✕" in the reading order that the existing test VQ-42 asserts as an expected value (`"… closed right after it started ✕ OnlineFix files …"` would become `"… native.log ✕"` at the end). Changing that expected text is not the Engineer's to do. The new order test is committed as `todo` (it reports, does not fail). Decision for the PM: (a) allow the VQ-42 expected strings to move the "✕" after the path (4 strings in `QuickExitCard.render.test.js`), then the Engineer applies the tried patch (one DOM move, one CSS line) and removes the `todo`; or (b) the Designer accepts X-first (screen spec 5 sentence), and the `todo` test is removed.
- Wording (Tester residual note): TROUBLESHOOTING.md section 3 now says "The next Windows game or native macOS program you start replaces that file" (both go through `spawn_native`, which recreates `native.log`; console games use `runner.log`).
- Nothing else changed; the r1 screenshots were not regenerated into the branch (re-run gives the same pictures apart from the clock).

Round 2 commands (from the worktree or a clean extract with `node_modules` linked):
```sh
node --test ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js scripts/ui-shots.test.mjs
npm run build
for s in 1280x800 1000x640 720x800; do o=docs/03-design/PC-QUICKEXIT-1/real; [ $s != 1280x800 ] && o=$o/$s; node scripts/ui-shots.mjs --item PC-QUICKEXIT-1 --size $s --out $o library:quick-exit library:quick-exit:generic library:quick-exit:steam library:quick-exit:long library:quick-exit:esc library:quick-exit:x library:quick-exit:play library:quick-exit:toast home:quick-exit home:quick-exit:long home:quick-exit:esc; done
```
Round 2 self-check (not a PASS confirmation), worktree and clean `git archive` extract of the code head: see the hand-back for the extract result.
- UI tests (the 3 files reading touched code): run, 129 tests, 128 pass, 0 fail, 1 todo (DEF-QEXIT-02). `npm run build`: run, built, no warnings.
- ui-shots, 11 PC-QUICKEXIT scenarios x 3 sizes: run, 33/33 ok.
- Rust: no Rust file changed; cargo fmt/clippy/tests not run (CD-006).
- Not run: the rest of `npm test` and of ui-shots (scoped). `home:update-toast` (not in scope, ran it once to look at Home toasts) FAILs "timed out waiting for the toast on library" identically on the r1 head `70639ca`, so it is not caused by r2; to be logged by the PM.
- Not verified: VQ-13 with two or more toasts (only one toast raised; the stack grows upward from the same bottom by construction), a card taller than the window minus the toast (toasts would leave the top), a real Tauri window, Home with a toast and a card on the real page (VQ-25 only by the unchanged class rule and test).

### Round 2, continued (DEF-QEXIT-02 after the Designer's ruling (a))
- Commits: `4e3968c` tests first (red: VQ-42 and the Tab-order test fail on the old DOM; the new ui-shots X-box check passes on the old DOM, 33/33, as the regression baseline), `6ba1a4c` fix (the code head), then one commit that adds only this section (its hash is in the hand-back).
- DEF-QEXIT-02 (fixed): in `QuickExitCard.svelte` the X button is now after the path in the DOM and `.x` has `grid-row: 1; grid-column: 3;`; `aria-label="Dismiss"` and the ✕ glyph unchanged (VQ-35). `QuickExitCard.render.test.js`: the 4 VQ-42 expected strings set exactly to the ruling (✕ last; the untitled case adds `/ ✕$/`); the `todo` Tab-order test is now a real test. `scripts/ui-shots.quickexit.mjs` measures the X box against the card's top-right corner (off Home 24 x 24 at right 13, top 16; Home 40u at right 16u, top 14u; +/- 0.5 px) and prints it in each note.
- X box, before (old DOM) and after (new DOM): identical in all 33 notes (whole notes identical). 1280x800 library 24 x 24 at 1223.0, 580.0 (toast variant 476.0, generic/steam 618.0); 1000x640 library 943.0, 420.0; 720x800 library 663.0, 580.0; Home 1280x800 (--u 0.7) 28 x 28 at 556.8, 468.9; 1000x640 (--u 0.7) 28 x 28 at 502.0, 316.9; 720x800 (--u 0.5) 20 x 20 at 364.0, 552.0.
- Screenshots (not committed; same as round 1): against the committed `docs/03-design/PC-QUICKEXIT-1/real/` 23/33 byte-identical; the 10 others differ only outside the card (Home clock and shelf glow at the top, a 2 x 2 px spot on the Playing banner or the toast edge), checked with ImageMagick difference boxes.

Round 2 continued, self-check (not a PASS confirmation):
- `node --test ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js scripts/ui-shots.test.mjs`: run, 129 tests, 129 pass, 0 fail, 0 todo.
- `npm run build`: run, built, no warnings.
- ui-shots, 11 PC-QUICKEXIT scenarios x 3 sizes (commands above): run, 33/33 ok, X box checked.
- Rust: no Rust file changed; cargo fmt/clippy/tests not run (CD-006).
- Not verified: real screen-reader announcement order (VoiceOver not run), real Tab presses on the real page (the order is asserted from the DOM order, the ui-shots do not press Tab), a real Tauri window.
