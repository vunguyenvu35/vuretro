---
id: SDP-STEAM-KEYFOCUS-1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/01-business-analysis/spec/keyfocus.md (approved); docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (ready, read from the main checkout)
links: STEAM-KEYFOCUS-1; CD-035
---
Role: engineer

# Implementation plan — STEAM-KEYFOCUS-1 (K1) a Windows game gets the keyboard without a click   Branch: feature/STEAM-KEYFOCUS-1
## 1. Scope: requirements, rules, ADRs, screens
REQ-KEYFOCUS-01..09; RULE-WINE-57, RULE-KF-01/02. No ADR (shell-only glue, TA design 1). No screen.
## 2. Approach: modules touched; API, stored format or IPC changes (none without an Accepted ADR)
- `src-tauri/src/front.rs`: `WINE_BUNDLE_ID`, trait `Activation`, pure `yield_to_wine`, macOS `AppKitActivation` (respondsToSelector / isActive / yieldActivationToApplicationWithBundleIdentifier:, BOOL read as u8), `yield_to_wine_now(&AppHandle)` hopping to the main thread with a 250 ms cap (no-op stub elsewhere); `raise_wine_game` gets `renew: Option<Box<dyn Fn() + Send>>` called right before `activateWithOptions:` (M2).
- `commands/launch.rs`: `launch_after_prepare` (yield only on `Ok(true)`, M1) and `renewal_for(windows_game, f)`.
- `commands/steam_play.rs`: `yield_if_seen` inside the `blocking` closure (M3).
- `crates/core/src/service.rs`: doc comment of `prepare_pc` corrected (M1).
- No API, IPC, event, stored format, setting, dependency or UI change.
## 3. Order of work and estimate
Red tests T1-T10 (commit), code (commit), checks, app bundle, handoff. About 2 h.
## 4. Tests: existing ones to run, new ones to write first (red)
New: T1-T3 (`front.rs`), T4-T7 (`launch.rs`), T8-T9 (`steam_play.rs`), T10 (`crates/core/tests/service.rs`, green at once, pins M1). Existing: all of `vuretro-core` and `vuretro-app` tests.
## 5. Risks, points needing a spike
The real effect (Q-01) is only seen in the stakeholder's runs; the main-thread hop must never block Play (250 ms cap).
## 6. Handoff conditions
fmt clean (root, src-tauri), clippy -D warnings and tests of vuretro-core and vuretro-app green, clean `git archive` run, app bundle built (not launched).
