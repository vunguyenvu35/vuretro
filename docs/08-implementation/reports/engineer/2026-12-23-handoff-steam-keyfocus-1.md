---
id: HANDOFF-STEAM-KEYFOCUS-1-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/01-business-analysis/spec/keyfocus.md (approved); docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (ready; sections 1, 2, 6, 9 M1-M4)
links: plan docs/08-implementation/reports/engineer/2026-12-23-plan-STEAM-KEYFOCUS-1.md; STEAM-KEYFOCUS-1; CD-035
---
Role: engineer

# Handoff — STEAM-KEYFOCUS-1 (K1) r1
- Branch: `feature/STEAM-KEYFOCUS-1` (worktree `.claude/worktrees/eng-keyfocus`), from `main` 6e20cfb. `main` has since moved to e6f7250 (docs only); not rebased.
- Commits:
  - `47d11b1`: red tests T1-T10 and the plan. T1-T9 did not compile against the old code; T10 was green at once, as the design says.
  - `02ae336`: the code.
  - The head commit: this report.
- Environment: macOS (Apple silicon, x86_64 toolchain), local only.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive` extract of `02ae336`, the last code commit; the head adds only this report: all ok (section 3).

## 1. Done (by requirement/task)
- `src-tauri/src/front.rs`:
  - `WINE_BUNDLE_ID`, the `Activation` port and the pure `yield_to_wine` (REQ-01..04, -09).
  - The macOS `AppKitActivation`. It checks `respondsToSelector:` and `isActive`, reading each `BOOL` as `u8`, then calls `yieldActivationToApplicationWithBundleIdentifier:`. A nil from any of these means no yield, never a panic.
  - `yield_to_wine_now(&AppHandle)`: hops to the main thread through `run_on_main_thread` inside an autorelease pool and waits at most 250 ms (M4). It is a no-op stub off macOS.
  - `raise_wine_game(asked, renew: Option<Renewal>)` runs the renewal right before `activateWithOptions:` (M2). The stub has the same signature.
- `commands/launch.rs`:
  - `launch_after_prepare`: yields only when the preparation returned `Ok(true)`, then launches (M1).
  - `renewal_for`: the raise gets the renewal only for a Windows game (T7).
- `commands/steam_play.rs`: `yield_if_seen` runs inside the `blocking` closure after the core call. It yields only for `Ok(Some(_))` (M3) and never from the `log` callback (REQ-02, -09).
- `crates/core/src/service.rs`: the doc comment of `prepare_pc` now matches the code (M1). No core API change.
- No UI, settings, IPC, event, stored format, dependency, Info.plist, entitlement, prefix or registry change (REQ-05..08). The diff adds no osascript, Apple Events, Accessibility or synthetic input.

## 2. How to build, run and check (copy-pasteable commands)
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-keyfocus
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && (cd src-tauri && cargo fmt --all --check)
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/keyfocus cargo clippy -p vuretro-core --all-targets -- -D warnings
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/keyfocus cargo test -p vuretro-core
(cd src-tauri && CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/keyfocus-tauri cargo clippy --all-targets -- -D warnings)
(cd src-tauri && CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/keyfocus-tauri cargo test)
git diff --name-only $(git merge-base main HEAD)..HEAD
```
App bundle for the real runs (built, not launched):
- Path: `/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/keyfocus-tauri/release/bundle/macos/Vuretro.app`
- The sidecar comes from `cargo build --release -p vuretro-runner` (target `keyfocus`), copied by hand to `src-tauri/binaries/vuretro-runner-x86_64-apple-darwin` (gitignored).
- Build command: `npx tauri build --config src-tauri/tauri.bundle.conf.json --config '{"bundle":{"createUpdaterArtifacts":false}}' --bundles app`, with `node_modules` symlinked from the main checkout.

## 3. Self-check results — not a PASS confirmation
| Check | Worktree | Clean extract of 02ae336 |
|---|---|---|
| `cargo fmt --all --check` (root, src-tauri) | ok | ok |
| clippy `-D warnings` vuretro-core | ok | ok |
| tests vuretro-core | 129 (1 ignored), architecture 4, service 161 ok | same |
| clippy `-D warnings` vuretro-app | ok | ok |
| tests vuretro-app | 29 ok (T1-T9 among them) | 29 ok |
| npm test / npm run build | skipped: no UI file in the diff. `vite build` ran only as the bundle's `beforeBuildCommand`. | - |
| Other crates (library, play, runner) | skipped: not changed and not dependents of the changed code | - |

## 4. Spec gaps, contradictions (expected values not changed)
- The design asks for a `log::debug!` line (sections 5 and 8), but `vuretro-app` has no `log` dependency and adding one is not mine to do. In its place, a debug build writes `yielded activation to Wine (macOS 14+) in N ms` to stderr through `cfg!(debug_assertions)`. The release bundle prints nothing. To read the elapsed time on real runs, the Tester needs a debug build started from a terminal.
- The helpers that are pure but used only on macOS have `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]`. This keeps clippy `-D warnings` clean on Windows and Linux.

## 5. Not done, known limitations, not verified
- Not verified on a real game: every effect of the change (Q-01). Nothing was launched: no Wine, no Steam, no game, no app. Next: AC-01..03 on the stakeholder's Mac with the bundle above.
- Not verified on a real macOS 13 machine: we have none. The "missing call" path is covered only by T2.
- Not verified on Windows or Linux: the stubs were not compiled there (CI off).
- Not verified: the 250 ms cap and the elapsed time on a real main thread.
- The design notes the pre-existing raise of the wrong Wine app (RAISE-WRONG-WINE-1), and this change leaves it unchanged.

## 6. Fix round
None (r1).
