---
id: TD-STEAM-KEYFOCUS-1
status: implemented (merged 4c46fcb, Tester PASS at code level; not yet accepted by the stakeholder on a build from main)
date: 2026-12-23
author-role: ta
sources: >
  docs/01-business-analysis/spec/keyfocus.md (approved 2026-12-23; REQ-KEYFOCUS-01..09, Q-03 accepted, Q-02 open);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md (section 5, K1; RULE-WINE-57);
  docs/04-wbs/backlog.md (STEAM-KEYFOCUS-1, CD-035); docs/03-design/STEAM-1/tech-design.md 6.2, 6.4;
  code read only, nothing run, on main at 6e20cfb (code identical to merge 35150c3; no code change between
  feature/STEAM-1-slice3-play 7464f82 and main): src-tauri/src/commands/launch.rs, src-tauri/src/commands/steam_play.rs,
  src-tauri/src/commands/mod.rs, src-tauri/src/front.rs, crates/core/src/service.rs, crates/core/src/service/steam_play.rs,
  crates/core/tests/service.rs;
  Apple AppKit API names (doc/knowledge, not re-read): -[NSApplication yieldActivationToApplicationWithBundleIdentifier:],
  -[NSApplication isActive], -[NSObject respondsToSelector:] (macOS 14+ for the yield)
links: STEAM-KEYFOCUS-1; CD-035; SPEC-KEYFOCUS; STEAM-1; STEAM-TRAY-1; PLAY-LOCK-01 (TD-PLAY-LOCK-01); ADR-012 (Accepted 2026-12-23, CD-038); DOCREF-SAD-2 (status line)
---
Role: ta

# Tech design: a Wine game gets the keyboard without a click (STEAM-KEYFOCUS-1, path K1)

Level 2. Status: **implemented** (merged into `main` in 4c46fcb on 2026-12-23, `front.rs` `Activation`, `yield_to_wine`, `yield_to_wine_now`; Tester PASS at code level; real runs and the stakeholder's acceptance on a build from `main` are pending; status line updated by DOCREF-SAD-2, checked with `git merge-base --is-ancestor 4c46fcb main`). Was: ready for build (STEAM-1 slice 3 is merged, CD-035 condition met). It implements the approved spec [keyfocus.md](../../01-business-analysis/spec/keyfocus.md). Line numbers are on `main` 6e20cfb (code identical to 35150c3). Nothing was built or run when this design was written.

Revision 2026-12-23 (after the slice 3 merge): line references moved to `main`; four mismatches with the merged code resolved (section 9); the Engineer's red tests listed (section 6); interaction with PLAY-LOCK-01 and the build order (section 10).

## 0. Summary

On macOS 14 and later, activation is cooperative. A Wine game asks only Wine apps of its own prefix to yield (RULE-WINE-57). vuretro, which is active when Play is pressed, is never asked. macOS may then leave vuretro active: the game's window shows, but the keys still go to vuretro. The fix: **vuretro yields activation to the bundle id `org.winehq.wine`** (every Wine process carries it, RULE-KF-01), at the moments a Windows game is about to ask for the front, and only while vuretro is still the active app.

No prefix, registry, system setting, entitlement, `Info.plist` or permission is involved (REQ-KEYFOCUS-05/06). vuretro does not activate, click, script or move anything new in this change. Nothing changes before macOS 14 or on other platforms (REQ-KEYFOCUS-04). No UI file changes (REQ-KEYFOCUS-07).

## 1. Components and where they live

All in the shell crate `vuretro-app` (`src-tauri`). Core (`vuretro-core`) gets no new API: one doc comment is corrected and one pinning test is added (section 9, M1).

| Piece | Where | What |
|---|---|---|
| `WINE_BUNDLE_ID` | `src-tauri/src/front.rs`, compiled on every OS | `"org.winehq.wine"` |
| port `Activation` | `src-tauri/src/front.rs`, compiled on every OS | `trait Activation { fn supported(&self) -> bool; fn we_are_active(&self) -> bool; fn yield_to(&self, bundle: &str); }` |
| decision `yield_to_wine(a: &dyn Activation) -> bool` | `src-tauri/src/front.rs`, every OS (so its tests run anywhere) | if `a.supported() && a.we_are_active()`, call `a.yield_to(WINE_BUNDLE_ID)` and return `true`; else do nothing, return `false` |
| real port `AppKitActivation` | `src-tauri/src/front.rs`, `#[cfg(target_os = "macos")]` | `supported`: `[NSApp respondsToSelector:@selector(yieldActivationToApplicationWithBundleIdentifier:)]` (a capability test, not a version string). `we_are_active`: `[NSApp isActive]`. `yield_to`: `[NSApp yieldActivationToApplicationWithBundleIdentifier:[NSString stringWithUTF8String:…]]`. `NSApp` = `[NSApplication sharedApplication]`; any nil means "not supported", never a panic |
| `yield_to_wine_now(app: &AppHandle)` | `src-tauri/src/front.rs`; macOS body, no-op stub `#[cfg(not(target_os = "macos"))]` (as `raise_wine_game` and `zoom_wine_window` at `front.rs:508-512`) | runs `yield_to_wine(&AppKitActivation)` on the **main thread** through `app.run_on_main_thread`, and waits for it on a `std::sync::mpsc` channel with `recv_timeout(250 ms)`; on timeout it goes on (never blocks Play). Callers are never on the main thread (section 2), so the wait cannot deadlock |
| step helpers | `commands/launch.rs` and `commands/steam_play.rs`, every OS | pure functions that fix the order, unit-tested with fakes (section 6) |

ObjC notes for the Engineer: reuse the `objc_msgSend` transmute pattern of `front.rs:20-70`, but read `BOOL` results (`isActive`, `respondsToSelector:`) as `u8`/`bool`, not `isize`: on arm64 only the low byte of a `BOOL` return is defined. `respondsToSelector:` takes a `SEL` argument; `yieldActivationToApplicationWithBundleIdentifier:` takes an `id` and returns `void`. Wrap in an autorelease pool.

No crate, dependency, IPC command, event, stored format or setting is added. This is shell-only platform glue, like `front.rs` today. No ADR (no contract between modules changes).

## 2. Where in the launch path (main)

| Path | Moment (main lines) | Why there |
|---|---|---|
| Windows game from the library (`launch_game`, `launch.rs:118-183`) | inside the `blocking` closure, after `prepared?` (`launch.rs:159`) and **immediately before** `core.launch_game(path, slot)` (`launch.rs:160`), **only when `prepare_pc` returned `Ok(true)`** (a Windows game with Wine ready, section 9 M1). Thread: a `spawn_blocking` worker | the game's window comes seconds after the spawn; the yield must be in force before Wine's first window asks for the front. `launch_game` also starts libretro games, which must not yield (a Steam in the tray could otherwise take the front, section 9 M2) |
| Windows game, renewal | `raise_wine_game` (`front.rs:14`), in the loop, right before `msg_opts(app, "activateWithOptions:", 3)` (`front.rs:100`): call the renewal first. The call site (`launch.rs:166-175`) passes the renewal only for a Windows game | covers games slower than the yield's validity (RULE-KF-02, unknown); `raise_wine_game` has already checked that vuretro is still frontmost (`front.rs:76-85`). Thread: the raise thread |
| Steam game (`play_steam_game`, `steam_play.rs:15-37`) | inside the `blocking` closure, after `core.play_steam_game` returns (`steam_play.rs:26-28`) and only when it is `Ok(Some(_))`; the closure then returns as today and `super::launch::watch` (`steam_play.rs:35`) follows. Thread: the `spawn_blocking` worker (not the async task, so no tokio worker waits) | Steam may take up to 180 s before the game is seen (ADR-011); a yield at Play time could have expired. This is the moment the game is about to show its window. `raise_wine_game` is **not** run for Steam games (`steam_play.rs:1-5`, STEAM-1 TD 6.4), so only the yield is used |
| Steam game, already running | the same call: `play_steam_game` returns `Ok(Some(running))` at once | REQ-KEYFOCUS-02 |
| Not used | during the waits L1-L3 / W1-W2 (the `log` callback at `steam_play.rs:26-28` never yields); on `Ok(None)` (already ended), on any `Err` (failed, cancelled by Stop waiting, busy, not set up) | Steam's sign-in window is the person's business (REQ-KEYFOCUS-02, second sentence) |
| Not touched | `launch_native` (`launch.rs:302-310`), `launch_demo` (`launch.rs:273-277`), `run_pc_installer`, `retry_pc_base` | outside the spec (PC library and Steam only). Native games started through Wine are a possible follow-up, not this item |

Each yield checks `[NSApp isActive]` first: if the person has moved to another app, nothing is yielded (REQ-KEYFOCUS-03). Yielding never takes focus by itself; it only lets a Wine app that asks for activation get it.

Effect on Steam's own windows: while a yield is in force, a Steam window that asks to activate could also come to the front. The stakeholder accepted this (Q-03, 2026-12-23).

## 3. Older macOS and other platforms

- macOS 13 and older: `respondsToSelector:` is false, so there is no yield; `raise_wine_game` keeps doing what it does today. REQ-KEYFOCUS-04 holds.
- Windows and Linux: `yield_to_wine_now` is a no-op stub; `raise_wine_game`'s stub (`front.rs:511-512`) gets the same new parameter and ignores it. The helpers compile on every OS and only call the stub.

## 4. Rule "do not drive other apps"

Ruling (unchanged): **K1 is allowed** (REQ-KEYFOCUS-06). `yieldActivation…` gives up vuretro's own claim; macOS decides; nothing is sent to the Wine process. No Accessibility, Apple Events or permission prompt. The existing `raise_wine_game` behaviour (activate, frame hand-back, centring through Accessibility) is outside this item and unchanged apart from the renewal call.

## 5. Privacy and permissions

Nothing is read or written. One optional `log::debug!` line, "yielded activation to Wine (macOS 14+)", with no app names and no PIDs. No TCC prompt. The diff must not touch `src-tauri/Info.plist`, entitlements, `tauri.conf.json` capabilities, any prefix, registry or settings code (AC-05).

## 6. Test strategy and the Engineer's red tests

Write these first (red), then the code. All are deterministic unit tests with fakes, compiled on every OS.

Helpers the tests drive (names are proposals; the Engineer may rename, keeping the behaviour):
- `launch.rs`: `fn launch_after_prepare<T>(prepared: Result<bool, String>, yield_now: impl FnOnce(), launch: impl FnOnce() -> Result<T, String>) -> Result<T, String>`: on `Err` returns it (no yield, no launch); on `Ok(true)` yields then launches; on `Ok(false)` launches only. Also `fn renewal_for(windows_game: bool) -> bool` or an `Option<…>` built at the call site.
- `steam_play.rs`: `fn yield_if_seen<T, E>(played: &Result<Option<T>, E>, yield_now: impl FnOnce())`: yields once only for `Ok(Some(_))`.

| # | Test (file) | Asserts | Req / AC |
|---|---|---|---|
| T1 | `the_yield_goes_to_wine_only_when_supported_and_the_app_is_in_front` (`front.rs` tests) | fake `Activation` over the 4 combinations: only `supported && active` records one `yield_to`, with exactly `"org.winehq.wine"`; returns `true` only then | 01, 02, 09 / AC-07 |
| T2 | `nothing_is_yielded_where_the_call_is_missing` (`front.rs`) | `supported = false`, active: no `yield_to` (macOS < 14) | 04 / AC-04 |
| T3 | `nothing_is_yielded_when_another_app_is_in_front` (`front.rs`) | supported, `we_are_active = false`: no `yield_to` | 03 / AC-03, AC-07 |
| T4 | `a_windows_game_yields_before_it_is_launched` (`launch.rs` tests) | `launch_after_prepare(Ok(true), …)` records `["yield", "launch"]` in that order | 01, 09 |
| T5 | `a_game_that_is_not_a_windows_game_does_not_yield` (`launch.rs`) | `Ok(false)` records `["launch"]` | 04, 09 |
| T6 | `a_failed_prepare_neither_yields_nor_launches` (`launch.rs`) | `Err(PC_BUSY)` / `Err("x")`: records nothing, returns the error unchanged | 09 |
| T7 | `the_raise_renews_the_yield_only_for_a_windows_game` (`launch.rs`) | the renewal is given to the raise for a Windows game and not for a libretro game | 01, 04 |
| T8 | `a_steam_game_yields_once_when_it_is_seen` (`steam_play.rs` tests) | `Ok(Some(_))` gives exactly one yield | 02, 09 |
| T9 | `a_steam_play_that_failed_was_cancelled_or_already_ended_does_not_yield` (`steam_play.rs`) | `Ok(None)`, `Err(Cancelled)`, `Err(Busy)`, `Err(NotSetUp)`, `Err(Other)`: no yield | 02, 09 |
| T10 | `preparing_a_windows_game_says_true_each_time_wine_is_ready` (`crates/core/tests/service.rs`, next to the test at line 3187) | after `install_core("wine")`, two calls of `prepare_pc` on the same Windows game both return `true`; a libretro path returns `false`. **Green at once**: it pins the existing behaviour the shell now relies on (M1), it is not red | 09 |

"Never during Steam's waits" (REQ-KEYFOCUS-09) is held by construction: `yield_if_seen` takes only the final result, and the `log` closure has no access to it. The Tester checks it in the diff (AC-07).

Off macOS (AC-04): the stubs are reviewed in the diff; no Linux/Windows build can run here (CI is off). Say so in the report.

Checks for this change (CD-006): `cargo fmt --all --check` (root and `src-tauri`); clippy `-D warnings` and tests of `vuretro-app` (`src-tauri`); tests and clippy of `vuretro-core` (only a doc comment and one test change there; `src-tauri` is its dependent and is run anyway). No UI checks (no UI file in the diff).

Real machine (the stakeholder; agents do not drive the UI): AC-01 (3 runs, one Windows game), AC-02 (3 runs, one Steam game, at least one with Steam already running and one with Steam stopped), AC-03 (one run per kind with Finder brought to the front before the window shows), and no permission prompt in any run. If some runs still need a click, the PM raises Q-02 (accept as a limit, or K1b).

## 7. Risks

| Risk | Mitigation |
|---|---|
| The yield expires before a slow game asks (validity undocumented) | renewal at the raise (Windows games) and the yield at "game seen" (Steam). If real runs still miss: Q-02 (K1b, `activateFromApplication:options:` on the game's PID), a later change |
| A fast Steam game asks before the yield (race) | the probe usually sees the game before its window (ADR-011). Fallback, only if the real run shows a miss: a second yield at the first `game-event` |
| Some games never ask for activation | out of reach of K1; one click as today (spec, out of scope) |
| A Steam dialog comes forward during the yield | accepted (Q-03) |
| The main-thread hop is slow (main thread busy) | 250 ms cap, then Play goes on without the yield |

## 8. Performance

Budget: the yield adds at most 10 ms to Play on an idle main thread and never more than 250 ms (the cap). Measure: one `log::debug!` with the elapsed time of `yield_to_wine_now` in a debug build, read once by the Tester on the real runs. Cost: three Objective-C messages per launch, plus one in each renewal. No polling, no timer, no new thread.

## 9. Mismatches with the merged code, resolved

| # | Draft said | Merged code | Resolution |
|---|---|---|---|
| M1 | yield "immediately before `core.launch_game`" | `launch_game` (`launch.rs:118`) runs **every** library game, libretro included (`service.rs:1643-1689` routes to `launch_pc` only when `sys.runtime == "wine"`) | yield only when `prepare_pc` returned `Ok(true)`. The code returns `true` exactly for a Windows game with Wine ready (`service.rs:1727-1751`); its doc comment (`service.rs:1724-1726`) wrongly says "`Ok(false)` when ... it is ready already". The Engineer corrects the comment to the code ("`Ok(true)` when it is a Windows game that was made ready; `Ok(false)` when it is not a Windows game or Wine is not set up yet") and adds T10. No new core API |
| M2 | renewal inside `raise_wine_game` | `raise_wine_game` is spawned for every started game (`launch.rs:166-175`), libretro included, and it activates the first regular app whose executable ends in `/wine` (`front.rs:86-103`) | the renewal is passed only for a Windows game (T7). New signature: `raise_wine_game(asked: Option<PathBuf>, renew: Option<Box<dyn Fn() + Send>>)`, stub likewise. The pre-existing behaviour (a libretro start, or a Windows start while Steam runs, may raise Steam's window) is **not** changed here; logged as a backlog candidate for the PM (section 11) |
| M3 | yield in the async `play_steam_game` command after `Ok(running)` | the core call runs in `blocking(...)` (`steam_play.rs:25-31`); afterwards the code is on a tokio worker | do the yield inside the `blocking` closure, after the core call, so the 250 ms wait never holds a tokio worker; the order "after the game is seen, before `watch`" is kept |
| M4 | "a small port ... the real one on AppKit" with no thread rule | `raise_wine_game` calls AppKit from a plain thread; `NSApplication` methods belong on the main thread | the real port runs only inside `yield_to_wine_now`, on the main thread via `run_on_main_thread`; the decision stays pure and testable |

No mismatch with the spec: REQ-KEYFOCUS-01..09 each map to section 2 and the tests in section 6.

## 10. Interaction with PLAY-LOCK-01 and build order

PLAY-LOCK-01 ([tech design](../PLAY-LOCK-01/tech-design.md)) changes `crates/core/src/model.rs` (`PlayingView`, `Overview.playing`), `crates/core/src/service.rs` (`begin()` at 2352-2440, `finish()`, `overview()`), core tests, `docs/02-architecture/INTERFACE-SPEC.md`, `ui/src/lib/mock.js` and the UI store. It **reads** `launch.rs` and `steam_play.rs` but does not change them. Its `s3` line references are still valid on `main` (no code changed between 7464f82 and 35150c3).

| Shared file | K1 | PLAY-LOCK-01 | Conflict |
|---|---|---|---|
| `crates/core/src/service.rs` | doc comment at 1724-1726 | `begin()`/`finish()`/`overview()` at 706, 2352-2541 | none expected (far apart) |
| `crates/core/tests/service.rs` | one test near 3187 | new tests | at most a trivial append conflict |
| `launch.rs`, `steam_play.rs`, `front.rs` | changed | read only | none |

Runtime: none. The yield does not touch the playing slot or `Overview`; the slot is taken and given back by `begin()` whatever K1 does. A page reload during a Steam wait (PLAY-LOCK-01 restored start) does not affect K1: the yield runs in the backend command when the game is seen, with or without a page.

Build order: **K1 first** (small, shell-only, about 150 lines with tests), then **PLAY-LOCK-01 rebased on it**. I see no reason otherwise; the two could even be built in parallel worktrees, but sequential keeps the merge trivial and the Tester's scopes separate (K1: Rust only; PLAY-LOCK-01: Rust and UI).

## 11. For the PM (not in this item)

- Backlog candidate (defect, pre-existing, found in the code, not run): `raise_wine_game` is started after every game start, libretro included (`launch.rs:166-175`), and it activates the first regular `/wine` app it finds (`front.rs:86-103`). With Steam running in the tray, starting a libretro game, or a Windows game whose window comes after Steam's entry in the list, may bring Steam's window to the front instead of the game. Fix idea: start the raise only for Windows games and pick the app by the game's own process tie. Not part of K1.
- Possible follow-up: native games run through Wine (`launch_native`) get no yield in K1 (spec scope).

## Not verified

- Every effect: K1 is a hypothesis (Q-01), not built and not run.
- The yield's lifetime and the selector on macOS 14.0 versus later minors (doc/knowledge).
- Whether a Wine game on Sikarugir asks for activation when its first window appears (DE source reading says yes: `cocoa_window.m:1753-1759`).
- The 250 ms main-thread cap and the 10 ms budget are estimates until the Tester reads the debug line.
- Off-macOS builds of the stubs (no Linux/Windows toolchain run; CI off).
