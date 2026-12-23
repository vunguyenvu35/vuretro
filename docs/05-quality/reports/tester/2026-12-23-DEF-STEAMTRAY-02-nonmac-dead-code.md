---
id: DEF-STEAMTRAY-02
status: closed
date: 2026-12-23
author-role: tester
sources: crates/library/src/adapters/engines.rs:35-57 at d576dfb/17f2b3c; .github/workflows/ci.yml:13,27; simulation in scratch (sim-nonmac, sim-nonmac-main)
links: STEAM-TRAY-1; TEST-STEAM-TRAY-1-r1; TEST-STEAM-TRAY-1-r2
---
Role: tester

# DEF-STEAMTRAY-02: on Linux and Windows `WinemacPairing` and `STEAM_WINEMAC` are dead code, so `cargo clippy --all-targets -- -D warnings` (ci.yml) gets two new errors

- Severity: minor   Priority (PM): P3
- Commit: a662676 (code); the same at 17f2b3c   Environment: macOS 27.2.1 arm64; the non-macOS build is simulated (no Linux or Windows target is installed)   Frequency: always, per the simulation
- Found in: r1, code review plus simulation   Owner: engineer   Status: closed (r2, 3569cf4)

## 1. Steps to reproduce
1. On an extract of 17f2b3c (scratch), replace `target_os = "macos"` with an OS name that matches nothing, in `crates/library/src` only.
2. Run `cargo clippy -p vuretro-library --lib`.
3. Do the same on an extract of `main` to get the baseline.

On a real Linux or Windows runner, run `cargo clippy --all-targets -- -D warnings`, as in `.github/workflows/ci.yml:27`, on the matrix `macos-latest, windows-latest, ubuntu-22.04`.

## 2. Expected result
- The change adds no warning to non-macOS builds.
- The handoff says the new code is macOS-only "except the pairing struct and constant". Those two items should then be used, or be `cfg(target_os = "macos")` with the U-02 test, or carry an explicit `allow`.

## 3. Actual result
Branch (simulated non-macOS):
```
warning: struct `WinemacPairing` is never constructed   --> crates/library/src/adapters/engines.rs:35:12
warning: constant `STEAM_WINEMAC` is never used          --> crates/library/src/adapters/engines.rs:49:11
```
- Both are new against `main`.
- A one-file `rustc` probe of the same shape (a `pub` const and struct in a private module, used only in a `#[cfg(test)]` test) gives the same two warnings.
- With `-D warnings` the lib target fails on ubuntu and windows.

## 4. Failing test / test to add
- No unit test fits.
- The check is a clippy run on a non-macOS target. CI does it when it is on (it is off since 2026-12-07). Locally it needs a Linux target, and only the PM installs one (PRO-22).

## 5. Notes on cause (optional)
- `mod engines` is private (`adapters/mod.rs:9`). On non-macOS builds the only users of these two items are the macOS-only `steam` module and the U-02 test.
- Out-of-scope finding for the backlog (PM): the same simulation on `main` already shows `function make_prefix_at is never used` (`wine_installer.rs:1531`). If that holds on a real runner, the non-macOS clippy on `main` is already red before this change. This is why the severity is minor rather than major. Not verified on a real Linux or Windows runner.

## 6. Retest (r2, head 3569cf4, code e839c47)
- Fix: `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]` on `WinemacPairing` and `STEAM_WINEMAC`. The U-02 pairing test still builds on every OS.
- The simulation was re-run on a clean extract of 3569cf4 (`target_os = "macos"` replaced by `nosuchos` in `crates/library/src`), with `cargo clippy -p vuretro-library --lib` and with `--all-targets`. The only lint left, apart from the simulation's own 67 `unexpected cfg` notes, is the pre-existing `make_prefix_at is never used` (`wine_installer.rs:1531`, the same on `main`).
- Not verified on a real Linux or Windows runner (no target installed; CI is off).
- Closed (simulated).
