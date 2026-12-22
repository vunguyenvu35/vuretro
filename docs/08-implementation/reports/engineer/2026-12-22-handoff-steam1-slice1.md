---
id: HANDOFF-STEAM-1-slice1-r1
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/03-design/STEAM-1/tech-design.md, docs/03-design/STEAM-1/screen-spec.md, docs/02-architecture/INTERFACE-SPEC.md 2.8, ADR-008, ADR-009, ADR-010
links: docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice1.md
---
Role: engineer

# Handoff — STEAM-1 slice 1 ("Setup + Open Steam") r1
- Branch: `feature/STEAM-1-slice1-setup` (worktree `.claude/worktrees/eng-steam1`, from `main` c0e7190). Commits: 9d6ffa5 (tests first, red), 896b038 (code), then this report (docs only). Environment run on: macOS (Darwin 27.2, x86_64 toolchain), Chrome headless for ui-shots.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive` extract of 896b038 (code head; the report commit after it is docs only): all pass (details in section 3).
- Merge condition (CD-029 = B): not before gate G-1 items 1 and 2 pass.

## 1. Done (by requirement/task)
- `core::steam` (rules, pure): state, status, issue kinds, setup record `state.json` v1, setup plan and resume (`effective_done`), space verdict, state derivation, progress gate (4/s). `SteamHost` port with defaults (no Steam off macOS). `App` use cases: `steam_status`, `setup_steam` (claim `steam`, one at a time, `busy`), `cancel_steam_setup`, `open_steam`, `steam_space`, `remove_steam`, `steam_needs_shutdown`, `steam_shutdown`, `steam_tick`.
- `vuretro-library::adapters::steam` (macOS only): command builder (closed enum of actions, absolute engine Wine, no `-login`), credential guard (only `state.json` and `system.reg` are read; sentinel and source-scan tests), process probe, setup steps (space, Sikarugir engine, sandboxed template prefix, Windows 10 + registry check, pinned installer download with size cap and SHA-256 pin, silent install, first start waiting for `steamwebhelper.exe`), Open Steam, shutdown (`-shutdown`, then `wineserver -k` / `-w`, bounded), Remove Steam (guarded path, set aside, delete on a thread, sweep leftovers), logs with caps, `RealSys` (sysinfo, ureq, existing engine/prefix helpers). Storage report gains group `steam` "Steam (with its games)", not cleanable.
- `src-tauri`: the six commands, `steam-setup-progress` (gated) and `steam-state` (supervisor thread, 10 s / 60 s), quit hook on `ExitRequested` (hide windows, close Steam on a thread, then quit; the second request passes), `with_steam` on macOS only.
- UI: Add games row (SM1-SM3, tooltips, `store` icon), `SteamDialog` (intro / working / sign in / ready / failed, focus, Esc, live region, no fields), Disk space Steam group (SR1-SR4, RC1-RC5 confirm, T5b/T6/T11), toasts T1, T4, T7-T10, `#steam=` mock routes, ui-shots scenarios.

## 2. How to build, run and check (copy-pasteable commands)
From the worktree root (`P=/Users/vunguyenvu/Projects/myapp/vuretro`):
```sh
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
CARGO_TARGET_DIR=$P/.claude/cargo-target/root cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=$P/.claude/cargo-target/root cargo test -p vuretro-core -p vuretro-library
(cd src-tauri && CARGO_TARGET_DIR=$P/.claude/cargo-target/tauri cargo clippy --all-targets -- -D warnings && CARGO_TARGET_DIR=$P/.claude/cargo-target/tauri cargo test)
node --test ui/src/lib/steam.test.js ui/src/components/SteamDialog.render.test.js scripts/ui-shots.test.mjs
npm run build
node scripts/ui-shots.mjs --item STEAM-1 library:menu:steam-setup library:menu:steam-open steam:intro steam:working steam:engine steam:signin steam:ready steam:failed settings:data:steam settings:data:steam-confirm
node scripts/ui-shots.mjs --size 720x800 --out docs/03-design/STEAM-1/real/720x800 steam:engine steam:failed library:menu:steam-setup
```
In a browser (`npm run dev`): `#library,steam=notSetUp|incomplete|stopped|working|engine40|signedOut|ready|failed-<kind>|nonmac` (see `ui/src/lib/mock.js`).

## 3. Self-check results: tests, fmt, clippy — not a PASS confirmation
In the worktree, at 896b038:
- `cargo fmt --check` (root and src-tauri): run, clean.
- clippy `-D warnings --all-targets` for vuretro-core, vuretro-library, vuretro-play, vuretro-runner: run, clean. src-tauri clippy: run, clean.
- `cargo test -p vuretro-core -p vuretro-library`: run, all pass (result lines 93 + 1 ignored, 4, 122, 529 + 13 ignored; includes the architecture test `core_is_pure` and the service tests). src-tauri tests: 15 pass.
- `npm test` (all 682 UI and script tests, wider than the scope because `store.svelte.js` and `mock.js` changed): run, all pass. `npm run build`: run, no warning.
- ui-shots: 10 STEAM-1 scenarios at 1280x800 and 3 at 720x800: run, ok, pictures in `docs/03-design/STEAM-1/real/` (`library-menu-steam-setup.png`, `library-menu-steam-open.png`, `steam-intro.png`, `steam-working.png`, `steam-engine.png`, `steam-signin.png`, `steam-ready.png`, `steam-failed.png`, `data-steam.png`, `data-steam-confirm.png`, `720x800/*`). Regression shots `settings:data`, `sidebar:expanded`, `library:menu:normal`, `home:open`: run, ok (scratchpad, not committed).
- Clean extract (PRO-34), `git archive 896b038` into the scratchpad, `node_modules` linked from the main checkout: fmt ok; root clippy ok; src-tauri clippy ok and 15 tests pass; `node --test` of the three Steam test files 125 pass; `npm run build` ok; `cargo test -p vuretro-core -p vuretro-library` all pass with a target folder of its own. With the shared PRO-32 target (`.claude/cargo-target/root`) the same command passed every test binary but the vuretro-library doc-test step failed to compile (`vuretro_core::steam` not found: rustdoc picked another checkout's `vuretro_core` from the shared folder); in the worktree the doc-test step passes. A tooling issue of the shared target folder, logged for the PM (out of scope, not fixed).
- Not run: vuretro-settings / vuretro-controls (not changed, and not dependents of the changed crates); the full workspace suite (not asked: "test all").

## 4. Spec gaps, contradictions (expected values not changed)
- Slice 1 has no signed-in probe (the tech design puts the `ActiveUser` read in a later slice), so a running Steam reports `signedOut`, `setup_steam` resolves `signedOut` and the dialog stays on "Sign in to Steam" (the screen spec's fallback, 2.2). `ready` is never reported in slice 1.
- Test inputs fixed after the red commit (no expected value of the spec changed; disclosed for the Tester): core `ProgressGate` test fed "too soon" at 700 ms after an admit at 260 ms, which is 440 ms and contradicts the 250 ms rule the same test checks; the input became 400 ms and a pass at 520 ms was added. Library `tests.rs`: two clippy-only rewrites (a type alias, `slice::from_ref`). Core `tests/service.rs`: the fake game of the "setup does not take the playing slot" test now ends by itself (`runner_ends_after_polls = Some(1)`), else `watch` waited forever.
- `steam_needs_shutdown` also answers true while a setup holds the claim, so quitting during a setup stops it (tech design 4.5 says "a setup that runs is stopped"; the port alone could not see a setup before its first Wine process).
- Port gained `has_processes()` (internal Rust trait, not IPC; INTERFACE-SPEC 2.8 unchanged).
- Open Steam returns once Steam is started (no wait for its window); no app activation call (no Accessibility, as the spec says).
- A `state.json` of another version makes setup refuse with `other` and leaves it untouched (version != 1 is never rewritten).
- The Add games menu's "Install a Windows game…" row wraps to two lines (56 px) in the real 199 px menu (as before this item); the Steam row is checked against a one-line row (37 px), the spec's `--menu-row`. Seen in `library-menu-steam-setup.png`; for the Designer.

## 5. Not done, known limitations, not verified (what was not run, on which OS), risks
- Nothing was run against real Wine, Steam, Valve's CDN or the engine download: every adapter test uses a fake `SteamSys`. `RealSys` (sysinfo process listing with `environ`, ureq fetch, `wine`/`wineserver` runs) is compiled and linted only. Not verified: that sysinfo can read `WINEPREFIX` from the environment of Sikarugir's processes (if not, the probe falls back to command lines containing the prefix path); that `steamwebhelper.exe` shows as such in the process list; that `-shutdown` closes Steam within 20 s.
- Not verified on a real Mac run of the app: the quit hook (macOS Cmd+Q path through `ExitRequested`), the supervisor events, Show in folder, the toasts.
- G-1 items 1 and 2 must pass before merge: (1) a person can sign in in Steam's own window on the Sikarugir engine prefix this setup makes (Windows 10, sandboxed folders, `mscoree,mshtml=` disabled); (2) Steam's library page draws after sign-in. Also worth confirming at G-1: the process names and the `WINEPREFIX` probe above, and the installer pin still matching Valve's current `SteamSetup.exe`.
- Only macOS was built; Windows and Linux builds compile the Steam commands with no host (`unavailable` / `notMac`), not built here.
- Not in slice 1 (later slices): Steam games in the library, Play through Steam, wait cards, play failures, uninstall in Steam, the not-enough-space intro (deferred in the spec).

## 6. Fix round: defects fixed and how to re-check them
None (r1).
