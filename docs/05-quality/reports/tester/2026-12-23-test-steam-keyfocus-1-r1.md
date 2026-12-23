Role: tester

---
id: TEST-STEAM-KEYFOCUS-1-r1
status: draft
date: 2026-12-23
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-23-handoff-steam-keyfocus-1.md (branch feature/STEAM-KEYFOCUS-1, head 7799454); docs/01-business-analysis/spec/keyfocus.md (approved); docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (ready); docs/06-governance/process.md ("Which checks to run")
links: STEAM-KEYFOCUS-1; CD-035; CD-006; PRO-34
---

# Test report: STEAM-KEYFOCUS-1 (K1) r1
- Build tested (commit): 7799454 (code commit 02ae336; red tests 47d11b1; base 6e20cfb). Clean `git archive` extract of 7799454 under the session scratchpad. Worktree `git status --porcelain` empty and HEAD = 7799454 (PRO-34 met).
- Date: 2026-12-23
- Environment: macOS 27.2.1 (build 26B131), x86_64 Rust toolchain. Target dirs: `.claude/cargo-target/test-keyfocus` (core) and `.claude/cargo-target/test-keyfocus-tauri` (src-tauri). `target/` was not used. CI is off, so all checks are local.

## 1. Verdict: PASS at code level
All scoped checks are green on a clean extract. T1-T9 did not compile against the old code (red first), and T10 pins behaviour that already existed. The code matches design M1-M4 and REQ-KEYFOCUS-04..09. There are 0 defects.

This PASS covers the code and the unit tests only. **AC-01, AC-02 and AC-03 (real Windows and Steam games, keys without a click, Finder in front) and the "no permission prompt" part of AC-05 are NOT verified by me.** They need the stakeholder's runs with the bundle `<repo>/.claude/cargo-target/keyfocus-tauri/release/bundle/macos/Vuretro.app`. Q-01 (is the hypothesis right?) stays open until those runs.

## 2. Figures
Scope from `git diff --name-only 6e20cfb...7799454`:
- `crates/core/src/service.rs` (doc comment only)
- `crates/core/tests/service.rs` (T10)
- `src-tauri/src/front.rs`
- `src-tauri/src/commands/launch.rs`
- `src-tauri/src/commands/steam_play.rs`
- two engineer `.md` reports (no checks needed)

Matching table rows: `crates/**/*.rs` (core crate checks; its dependent src-tauri is covered by the Tauri checks below) and `src-tauri/src/**` (Tauri checks).

- `cargo fmt --all --check` (root): run, ok
- `cargo fmt --all --check` (src-tauri): run, ok
- `cargo clippy -p vuretro-core --all-targets -- -D warnings`: run, ok
- `cargo test -p vuretro-core`: run, ok. Lib: 129 passed, 1 ignored (pre-existing). Architecture: 4 passed. Service: 161 passed, including T10 `preparing_a_windows_game_says_true_each_time_wine_is_ready`.
- `cargo clippy --all-targets -- -D warnings` (src-tauri, vuretro-app): run, ok. This also covers `cargo check` of src-tauri against core.
- `cargo test` (src-tauri): run, 29 passed, 0 failed. T1-T3 are in `front::tests`, T4-T7 in `commands::launch::tests`, T8-T9 in `commands::steam_play::tests`.
- `cargo test yield -- --test-threads=1` (src-tauri) run 3 times: 9/9 passed each time (T1-T9). The results are the same on every run.
- Red first: run. `cargo test --no-run` in src-tauri on a clean extract of 47d11b1 fails with 10 errors: `Activation`, `yield_to_wine`, `WINE_BUNDLE_ID`, `launch_after_prepare`, `renewal_for` and `yield_if_seen` are not found. `git diff 47d11b1 02ae336` touches no test code, so no expected value was changed after the red commit. The design says T10 is green at once.
- `npm test` / `npm run build`: skipped. The diff has no file under `ui/` (no UI change, REQ-KEYFOCUS-07).
- Other crates (library, play, runner, settings, controls): skipped. They did not change and do not depend on the changed code.
- Full suite: skipped. The user did not ask for "test all".
- Linux and Windows builds of the stubs: skipped. Only the `aarch64-apple-darwin` and `x86_64-apple-darwin` targets are installed, and CI is off. The stubs were checked by reading the diff only (section 6, AC-04).
- Design gate / screenshots: skipped. The item has no screen.

## 3. Defects
New: none. Closed: none. Open: none.

## 4. Beyond the suite
- **AppKit selector probe**, run without starting any app. I compiled a small C program in the scratchpad, for x86_64 and arm64, that only asks the Objective-C runtime about `NSApplication`. It creates no `NSApp` and opens no window. Results:
  - `NSApplication` instances respond to `yieldActivationToApplicationWithBundleIdentifier:`. The type encoding is `v24@0:8@16`, which is void(id, SEL, id) and matches the `extern "C" fn(Id, Sel, Id)` cast.
  - `isActive` is encoded `c16@0:8` (signed char) on x86_64 and `B16@0:8` (bool) on arm64. Reading it as `u8` and testing `!= 0` is correct on both.
  - `respondsToSelector:` and `+sharedApplication` exist.
  - So on this Mac `supported()` would be true, and the selector name has no typo.
- **Bundle architecture**, run: `file` shows `vuretro` and `vuretro-runner` in the bundle are Mach-O x86_64, so they run under Rosetta. The probe shows the same selectors on x86_64. I did not check that the bundle was built from exactly 02ae336/7799454: it was built by the Engineer, and I did not rebuild it.
- **Code review** (read only, not run):
  - Threading: `yield_to_wine_now` is called only from the `spawn_blocking` worker of `launch_game` and of `play_steam_game` (`commands::blocking` uses `tauri::async_runtime::spawn_blocking`), and from the raise thread through the renewal. It is never called from the main thread or a tokio worker. If it were ever called from the main thread, `recv_timeout(250 ms)` would cost 250 ms but could not deadlock.
  - If the main thread never runs the closure, `tx` is dropped or the 250 ms wait expires. Either way Play goes on.
  - The autorelease pool wraps the AppKit messages, and the `NSString` is autoreleased inside it.
  - Every object (class, `NSApp`, string) is checked for nil, and `yield_to` checks `respondsToSelector:` again before it sends the message.
- **Extra cases reasoned from the code** (pure helpers; T4-T9 already exercise them):
  - Prepared `Ok(true)` but `core.launch_game` returns `Ok(None)` or `Err`: the yield has already been made. That is harmless, because a yield takes nothing by itself.
  - Steam game already running: `play_steam_game` returns `Ok(Some)` at once, so there is one yield (T8 path).
  - Stop pressed during the wait: `Err(Cancelled)` gives no yield (T9).
  - The `log` closure in `steam_play.rs` only sends `pc-preparing` and cannot reach the yield. REQ-09 ("never during Steam's waits") holds by construction.
- **Real game or app run: not done.** The task forbids starting Wine, Steam, games or the app. See section 5.

## 5. Not run, and why
- AC-01, AC-02, AC-03: these need real games and the stakeholder at the Mac. Agents do not drive the UI.
- AC-05, "no permission prompt during the runs" part: this belongs to the stakeholder's runs. The diff part was checked (section 6).
- The 250 ms limit and the elapsed time on a real main thread (design section 8): the debug stderr line is printed only by a debug build started from a terminal. The release bundle prints nothing. Not measured.
- macOS 13 or older: there is no machine to try it on. Only T2 and the `respondsToSelector:` check in the code cover it.
- Windows and Linux compile of the stubs: no toolchain or CI (section 2).

## 6. Traceability
| Req / AC | Covered by | Status |
|---|---|---|
| REQ-01 / AC-01 (PC game, keys without a click) | T1, T4, T7; M1, M2 in code | Logic passes. Real run not verified (stakeholder). |
| REQ-02 / AC-02 (Steam game, including one already running) | T1, T8, T9; M3 in code | Logic passes. Real run not verified (stakeholder). |
| REQ-03 / AC-03 (another app in front) | T3; `isActive` checked in `yield_to_wine`; the raise already checks that vuretro is frontmost | Logic passes. Real run not verified (stakeholder). |
| REQ-04 / AC-04 (macOS < 14, Windows, Linux) | T2, T5. Read: the yield is guarded by `respondsToSelector:`. `yield_to_wine_now` and `raise_wine_game` have `#[cfg(not(target_os = "macos"))]` no-op stubs with matching signatures, and `Renewal`, `renewal_for`, `launch_after_prepare` and `yield_if_seen` are OS-neutral. | Passes by review and tests. No off-macOS compile (section 5). |
| REQ-05, -06 / AC-05 (no settings, prefix, registry, plist, entitlement, dependency; no driving other apps) | Diff read. Zero changed lines in any `Cargo.toml`, `Cargo.lock`, `Info.plist`, `*.entitlements` or `tauri*.conf.json`. A grep of the diff finds no `osascript`, `NSAppleScript`, Apple Events, `AXUIElement`, `CGEvent` or `Command::new`. The only new system call is the cooperative yield (plus `isActive` and `respondsToSelector:`). No new dependency: raw `objc` and AppKit FFI, as already used in `front.rs`. | Diff part passes. The "no prompt" part needs the stakeholder. |
| REQ-07, -08 / AC-06 (nothing new on screen, automatic) | No `ui/` file and no setting, IPC command or event added | Passes. |
| REQ-09 / AC-07 (unit tests) | T1-T10 exist, were red first (T1-T9) and pass | Passes. |

Design conformance:
- M1: the yield runs only when `prepare_pc` returned `Ok(true)`, and the doc comment was corrected. T10 pins that `prepare_pc` keeps returning `true`.
- M2: the renewal is passed to `raise_wine_game` only for a Windows game and is called just before `activateWithOptions:`. The stub has the new signature.
- M3: the yield runs inside the `blocking` closure after `core.play_steam_game`, only for `Ok(Some(_))`, and before `watch`.
- M4: the real port runs only inside `run_on_main_thread`, with a 250 ms `recv_timeout`. The decision `yield_to_wine` stays pure.

The two departures are both accepted, not defects:
- stderr in debug builds in place of `log::debug!`: `vuretro-app` has no `log` dependency, and adding one would be a dependency change outside the Engineer's remit. The design calls the line optional. The text has no app names and no PIDs (privacy, design section 5), and release builds print nothing. One small difference: the line is printed only when the yield happened, so a timeout or a "not active" case leaves no trace. That is enough for reading the elapsed time once on a real run.
- `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]` on `WINE_BUNDLE_ID`, `Activation` and `yield_to_wine`: these items are used only by the macOS port outside tests, so without the attribute clippy `-D warnings` would fail on Linux and Windows. The attribute is scoped to those platforms and keeps the tests compiled on every OS, as design section 1 asks. `#[cfg(any(target_os = "macos", test))]` would be an equivalent alternative.

## 7. Residual risks and recommendations
- Q-01 is still a hypothesis. If AC-01 or AC-02 still need a click in some runs, the PM raises Q-02 (accept it as a limit, or do K1b).
- A pre-existing interaction, not changed here and not a defect of this item: about 2.5 s after the raise, `give_frame` activates vuretro and then the game again. Under cooperative activation, vuretro's self-activation may be refused while the game is in front. If so, it is a no-op, the game keeps the front, and that is harmless. During AC-01 the stakeholder should watch whether the keys stay in the game after the frame hand-back, about 3 s after the window shows.
- RAISE-WRONG-WINE-1 (pre-existing, in the backlog): with Steam running, the renewal and the raise can target Steam's `/wine` app first. AC-01 run with Steam open may show it. That would be that bug, not K1.
- To read the elapsed time of the yield, run a debug build from a terminal. The release bundle prints nothing.
- The bundle is x86_64 (Rosetta). The selectors were confirmed for x86_64 (section 4).
