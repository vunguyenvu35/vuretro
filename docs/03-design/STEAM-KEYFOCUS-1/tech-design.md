---
id: TD-STEAM-KEYFOCUS-1
status: draft
date: 2026-12-23
author-role: ta
sources: >
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md (section 5, K1; RULE-WINE-57);
  docs/04-wbs/backlog.md (STEAM-KEYFOCUS-1, CD-035); src-tauri/src/front.rs (raise_wine_game, give_frame) and
  src-tauri/src/commands/launch.rs:160-176 read on main 2026-12-23; docs/03-design/STEAM-1/tech-design.md 6.2, 6.4;
  Apple AppKit API names (doc/knowledge, not re-read): -[NSApplication yieldActivationToApplicationWithBundleIdentifier:],
  -[NSApplication yieldActivationToApplication:], -[NSRunningApplication activateFromApplication:options:] (macOS 14+)
links: STEAM-KEYFOCUS-1; CD-035; STEAM-1; STEAM-TRAY-1; ADR-012 (Proposed)
---
Role: ta

# Tech design: a Wine game gets the keyboard without a click (STEAM-KEYFOCUS-1, path K1)

Level 2. Status: draft for the Engineer. Code starts only after STEAM-1 slice 3 is merged (CD-035). There is no spec of this item yet: the BA states the requirement from the backlog's draft acceptance. This design assumes those four criteria. Nothing here is built or run.

## 0. Summary

On macOS 14 and later, activation is cooperative. A Wine game asks only Wine apps of its own prefix to yield (RULE-WINE-57). vuretro, which is active when Play is pressed, is never asked. macOS may then leave vuretro active: the game's window shows, but the keys still go to vuretro. The fix: **vuretro yields activation to the bundle id `org.winehq.wine`** (every Wine process carries it), at the moments a game is about to ask for the front, and only while vuretro is still the active app.

No prefix, registry, system setting or permission is involved. vuretro does not activate, click, script or move anything in this change. Nothing changes before macOS 14 or on other platforms.

## 1. Components and where they live

| Piece | Where | What |
|---|---|---|
| `front::yield_to_wine()` | `src-tauri/src/front.rs` (macOS, next to `raise_wine_game`, same `objc_msgSend` helpers); no-op stub off macOS | On the **main thread** (`AppHandle::run_on_main_thread`): if `NSApp` responds to `yieldActivationToApplicationWithBundleIdentifier:` (the macOS 14+ test, by `respondsToSelector:`, not a version string) **and** `[NSApp isActive]`, call it with `@"org.winehq.wine"`. Otherwise do nothing. It never fails loudly: any nil means no-op |
| A small port for tests | `src-tauri/src/front.rs`: `trait Activation { fn supported(&self) -> bool; fn we_are_active(&self) -> bool; fn yield_to(&self, bundle: &str); }`, the real one on AppKit, a recording fake in tests | so the decision and the call order are unit-tested without AppKit |
| Constant | `WINE_BUNDLE_ID = "org.winehq.wine"` | verified in the engine's embedded `Info.plist` (DE) |

No crate, IPC, stored format or setting is added. Core (`vuretro-core`) is unchanged: this is shell-only platform glue, like `front.rs` today.

## 2. Where in the launch path

| Path | Moment | Why there |
|---|---|---|
| Windows game (`launch_game` → `launch_pc`) | in `commands/launch.rs`, **immediately before** `core.launch_game(path, slot)` runs (after `pc-prepared`), so the yield is in force when Wine's first window asks for the front | the game's window comes some seconds after the spawn. The yield is a standing permission granted to that bundle id; how long it lasts is not documented (DE: unknown), so it is also renewed at the next row |
| Windows game, renewal | inside the existing `raise_wine_game` loop. When it finds the first regular Wine app (the moment it would call `activateWithOptions:`), call `yield_to_wine()` first | it covers games slower than the yield's validity; `raise_wine_game` already checks that vuretro is still in front |
| Steam game (`play_steam_game`) | in `commands/steam_play.rs`, once `core.play_steam_game` returns `Ok(running)` (the game's process has been seen, ADR-011), **before** `super::launch::watch` | Steam may take up to 180 s before the game exists, so a yield at Play time could have expired. This is the moment the game is about to show its window. `raise_wine_game` is **not** run for Steam games (STEAM-1 TD 6.4: it would raise Steam's window), so only the yield is used |
| Steam game, already running | the same call covers it: `play_steam_game` returns `Running` at once and the yield lets the game take the front when Steam brings it forward | |
| Not used | while the Steam wait shows W1/W2 (Steam's own sign-in window) | yielding then would let Steam's window take the front over vuretro's wait card; Steam's sign-in window is the person's business and they click it |

Each call checks `[NSApp isActive]` first. If the person has moved to another app, nothing is yielded (the same rule as `raise_wine_game`, "nothing is taken from them"). Yielding never takes focus away by itself; it only allows a Wine app that asks for activation to get it.

Effect on Steam's own windows: while a yield is in force, a Steam window that asks to activate (for example the helper showing a dialog) could also come to the front. That is acceptable, because the person pressed Play on a Steam game and Steam's dialogs belong to that flow (opinion).

## 3. Older macOS and other platforms

- macOS 13 and older: `respondsToSelector:` is false, so there is no yield. Activation there is not cooperative, and the existing `raise_wine_game` already does `activateWithOptions:` while vuretro is in front. Criterion (3), "nothing changes before 14", holds.
- Windows and Linux: the stub is a no-op. Their launch paths are not touched.

## 4. Rule "do not drive other apps" (asked by the PM)

Ruling: **K1 is allowed.**
- The project rule forbids scripting or controlling other apps: osascript, synthetic clicks or keys, Accessibility control (memory and AGENT.md spirit, ADR-008 "no keystroke, click or Accessibility call").
- `yieldActivation…` is Apple's cooperative-activation API. It gives up vuretro's own claim, and macOS decides what happens; nothing is sent to the Wine process.
- No permission prompt, no Accessibility and no Apple Events entitlement is needed (doc/knowledge). The app's entitlements and `Info.plist` are unchanged.
- The existing `raise_wine_game` (activate, then the frame hand-back, then the centre via Accessibility, already asked once) is outside this item and unchanged.

## 5. Privacy and permissions

Nothing is read or written. No process data, no file, no log value. One optional `log::debug` line, "yielded activation to Wine (macOS 14+)", with no app names and no PIDs. No TCC prompt appears. The Tester confirms that no new system dialog shows on a fresh user account (R-run).

## 6. Test strategy

| Test | Kind | What |
|---|---|---|
| decision | `src-tauri` unit, fake `Activation` | yield only when `supported && we_are_active`; not when unsupported (macOS < 14), not when another app is in front; bundle id exactly `org.winehq.wine` |
| order, Windows game | `src-tauri` unit around a small `launch_steps(…)` function extracted from the command, with fakes | the yield is recorded **before** the fake `launch_game` call; renewed when the fake `raise` finds a Wine app |
| order, Steam game | same, for the `play_steam_game` command (a small extracted step function with fakes) | the yield happens once, after `Running` is returned and before `watch`; never during the waits W1/W2 or L1-L3; never when the play failed or was cancelled |
| no-op off macOS | `cfg` unit | the stub compiles and does nothing |
| UI | none | no screen change |

Real machine (the stakeholder; agents do not drive the UI):
- macOS 14+: one Windows game (for example a DXVK game) and one Steam game (Spacewar or Pentasma) are started from vuretro. Type in the game without clicking: the keys reach it. Three runs each.
- With vuretro sent to the back before the game opens: the game does not steal the front from the other app (the yield is skipped).

Not testable in CI: everything AppKit; CI is off anyway.

## 7. Risks

| Risk | Mitigation |
|---|---|
| The yield expires before a slow game asks (validity undocumented) | renewal at the raise and at the Steam "game seen" moment; if still seen, K1b (`activateFromApplication:options:` on the game's PID once known), a later change |
| The game asks before vuretro's yield (a race on a fast start) | the yield happens before the spawn for Windows games. For Steam the game is seen by the probe (ADR-011) before its window usually appears; if a fast game wins the race, a second yield at the first `game-event` is the fallback, added only if the real run shows the miss |
| Some games never ask for activation | out of reach of K1; the person clicks once, as today |
| The Steam helper takes the front with a dialog during the yield | acceptable (section 2) |

## 8. Performance

One or two Objective-C messages on the main thread per launch: negligible. No polling is added.

## Not verified

- Every effect: K1 is a hypothesis (DE), not run.
- The yield's lifetime and the exact selector availability on macOS 14.0 vs later minors (doc/knowledge).
- Whether a Wine game on Sikarugir actually asks for activation when its first window appears (DE source reading says yes: `cocoa_window.m:1753-1759`).
