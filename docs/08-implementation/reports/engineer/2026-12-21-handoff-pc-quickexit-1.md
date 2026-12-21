---
id: HANDOFF-PC-QUICKEXIT-1-r1
status: draft
date: 2026-12-21
author-role: engineer
sources: docs/01-business-analysis/spec/pc-quickexit.md (rev. 2); docs/03-design/PC-QUICKEXIT-1/tech-design.md; docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md; docs/03-design/PC-QUICKEXIT-1/screen-spec.md; docs/08-implementation/reports/engineer/2026-12-21-plan-PC-QUICKEXIT-1.md
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; CD-026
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
None (first round).
